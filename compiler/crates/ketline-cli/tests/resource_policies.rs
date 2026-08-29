use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ketline::resource_policy::LoadedResourcePolicy;
use serde_json::{json, Value};

const MODEL_HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repository root")
}

fn policy(physical_qubits: u64, runtime_ns: u64, error: f64) -> String {
    json!({
        "schema": "ketline.estimated-resource-policy.v1",
        "id": "test-policy",
        "version": "1.0.0",
        "estimator": {
            "package": "qdk",
            "interface": "qdk.qre",
            "model_sha256": MODEL_HASH
        },
        "selection": "first",
        "unknown_value": "reject",
        "limits": {
            "physical_qubits": physical_qubits,
            "runtime_ns": runtime_ns,
            "error": error
        }
    })
    .to_string()
}

fn estimate(physical_qubits: Value, runtime_ns: Value, error: Value) -> String {
    json!({
        "schema": "ketline.qdk-estimate.v1",
        "status": "passed",
        "estimator": {"package": "qdk", "interface": "qdk.qre"},
        "model": {"sha256": MODEL_HASH},
        "estimates": [{
            "physical_qubits": physical_qubits,
            "runtime_ns": runtime_ns,
            "error": error
        }]
    })
    .to_string()
}

fn evaluate(policy_json: &str, estimate_json: &str) -> Result<Value, &'static str> {
    let loaded = LoadedResourcePolicy::from_json("policy.json".to_string(), policy_json)
        .map_err(|error| error.code)?;
    loaded
        .evaluate("estimate.json", estimate_json)
        .map_err(|error| error.code)
}

#[test]
fn each_estimated_resource_passes_below_and_at_its_limit() {
    let cases = [
        (
            policy(11, 20, 0.5),
            estimate(json!(10), json!(20), json!(0.5)),
        ),
        (
            policy(10, 21, 0.5),
            estimate(json!(10), json!(20), json!(0.5)),
        ),
        (
            policy(10, 20, 0.6),
            estimate(json!(10), json!(20), json!(0.5)),
        ),
        (
            policy(10, 20, 0.5),
            estimate(json!(10), json!(20), json!(0.5)),
        ),
    ];
    for (policy_json, estimate_json) in cases {
        let report = evaluate(&policy_json, &estimate_json).expect("boundary must pass");
        assert_eq!(report["status"], "passed");
        assert_eq!(report["decisions"].as_array().unwrap().len(), 3);
    }
}

#[test]
fn each_estimated_resource_rejects_a_value_above_its_limit() {
    let cases = [
        (policy(9, 20, 0.5), "R013"),
        (policy(10, 19, 0.5), "R014"),
        (policy(10, 20, 0.4), "R015"),
    ];
    let estimate_json = estimate(json!(10), json!(20), json!(0.5));
    for (policy_json, expected) in cases {
        assert_eq!(evaluate(&policy_json, &estimate_json), Err(expected));
    }
}

#[test]
fn each_unknown_required_value_fails_closed() {
    let policy_json = policy(10, 20, 0.5);
    for estimate_json in [
        estimate(Value::Null, json!(20), json!(0.5)),
        estimate(json!(10), Value::Null, json!(0.5)),
        estimate(json!(10), json!(20), Value::Null),
    ] {
        assert_eq!(evaluate(&policy_json, &estimate_json), Err("R012"));
    }
}

#[test]
fn unknown_policy_and_model_mismatch_fail_closed() {
    let invalid = policy(10, 20, 0.5).replace(
        "ketline.estimated-resource-policy.v1",
        "ketline.estimated-resource-policy.v2",
    );
    assert_eq!(
        LoadedResourcePolicy::from_json("policy.json".to_string(), &invalid)
            .expect_err("unknown policy must fail")
            .code,
        "R011"
    );

    let mismatched =
        estimate(json!(10), json!(20), json!(0.5)).replace(MODEL_HASH, &"b".repeat(64));
    assert_eq!(evaluate(&policy(10, 20, 0.5), &mismatched), Err("R016"));
}

#[test]
fn policy_hash_and_decisions_are_deterministic() {
    let policy_json = policy(10, 20, 0.5);
    let estimate_json = estimate(json!(10), json!(20), json!(0.5));
    let first = evaluate(&policy_json, &estimate_json).expect("first evaluation");
    for _ in 0..10 {
        assert_eq!(
            evaluate(&policy_json, &estimate_json).expect("repeated evaluation"),
            first
        );
    }
    assert_eq!(first["policy"]["sha256"].as_str().unwrap().len(), 64);
}

#[test]
fn checked_in_policies_have_stable_model_bindings() {
    let root = repository_root();
    for (policy_name, model_name) in [
        ("qdk-reference-v1.json", "qdk-gate-based-v1.json"),
        ("qdk-bell-reference-v1.json", "qdk-gate-based-v1.json"),
        (
            "qdk-conservative-v1.json",
            "qdk-gate-based-conservative-v1.json",
        ),
    ] {
        let policy_path = root.join("policies").join(policy_name);
        let model_path = root.join("models").join(model_name);
        let contents = fs::read_to_string(&policy_path).expect("read policy");
        let loaded = LoadedResourcePolicy::from_json(policy_name.to_string(), &contents)
            .expect("load policy");
        let model_hash = ketline::evidence::sha256(&fs::read(model_path).expect("read model"));
        assert_eq!(loaded.policy.estimator.model_sha256, model_hash);
    }
}

#[test]
fn failed_cli_policy_does_not_generate_output() {
    let directory = temporary_directory("policy-rejection");
    fs::create_dir_all(&directory).expect("create temporary directory");
    let policy_path = directory.join("policy.json");
    let estimate_path = directory.join("estimate.json");
    let output_path = directory.join("policy-report.json");
    fs::write(&policy_path, policy(9, 20, 0.5)).expect("write policy");
    fs::write(&estimate_path, estimate(json!(10), json!(20), json!(0.5))).expect("write estimate");

    let result = Command::new(env!("CARGO_BIN_EXE_ketline"))
        .args([
            "enforce-estimate",
            estimate_path.to_str().unwrap(),
            "--policy",
            policy_path.to_str().unwrap(),
            "--output",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("run policy command");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("R013"));
    assert!(!output_path.exists());
}

#[test]
fn evidence_records_policy_hash_and_all_decisions() {
    let root = repository_root();
    let source_path = root.join("examples/01-bell-pair.ket");
    let source = fs::read_to_string(&source_path).expect("read source");
    let (program, analysis) = ketline::check_source(&source).expect("check source");
    let profile =
        ketline::profile::LoadedProfile::load(&root.join("profiles/qir-runner-adaptive-v1.json"))
            .expect("load profile");
    let model_contents = "{\"schema\":\"ketline.qdk-resource-model.v1\",\"model\":\"test\"}";
    let model_hash = ketline::evidence::sha256(model_contents.as_bytes());
    let source_hash = ketline::evidence::sha256(source.as_bytes());
    let qir_hash =
        ketline::evidence::sha256(ketline::build_qir(&source).expect("build QIR").as_bytes());
    let kir_hash =
        ketline::evidence::sha256(ketline::build_kir(&source).expect("build KIR").as_bytes());
    let estimator_contents = json!({
        "schema": "ketline.qdk-estimate.v1",
        "status": "passed",
        "source": {"sha256": source_hash},
        "kir": {"sha256": kir_hash},
        "qir": {"sha256": qir_hash},
        "estimator": {"package": "qdk", "interface": "qdk.qre"},
        "model": {"sha256": model_hash},
        "estimates": [{"physical_qubits": 10, "runtime_ns": 20, "error": 0.5}]
    })
    .to_string();
    let policy_contents = policy(10, 20, 0.5).replace(MODEL_HASH, &model_hash);
    let report = ketline::evidence::generate(
        "examples/01-bell-pair.ket",
        &source,
        &program,
        &analysis,
        &profile,
        ketline::evidence::ExternalInputs {
            model: Some(ketline::evidence::ExternalEvidence {
                path: "models/test.json".to_string(),
                contents: model_contents.to_string(),
            }),
            estimator_report: Some(ketline::evidence::ExternalEvidence {
                path: "reports/test.json".to_string(),
                contents: estimator_contents,
            }),
            resource_policy: Some(ketline::evidence::ExternalEvidence {
                path: "policies/test.json".to_string(),
                contents: policy_contents,
            }),
            runtime_result: None,
        },
    )
    .expect("generate evidence");
    let value: Value = serde_json::from_str(&report).expect("parse evidence");
    assert_eq!(value["schema"], "ketline.evidence-report.v6");
    assert_eq!(value["passes"].as_array().unwrap().len(), 9);
    assert_eq!(
        value["estimated_resource_policy"]["policy"]["sha256"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
    assert_eq!(
        value["estimated_resource_policy"]["decisions"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

fn temporary_directory(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!("ketline-{label}-{nonce}"))
}
