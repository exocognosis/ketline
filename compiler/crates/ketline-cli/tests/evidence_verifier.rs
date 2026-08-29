use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ketline::evidence::{ExternalEvidence, ExternalInputs};
use serde_json::{json, Value};

type Tamper = Box<dyn Fn(&mut Value)>;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repository root")
}

fn evidence_report() -> String {
    let root = repository_root();
    let source = fs::read_to_string(root.join("examples/01-bell-pair.ket")).expect("read source");
    let (program, analysis) = ketline::check_source(&source).expect("check source");
    let mut profile =
        ketline::profile::LoadedProfile::load(&root.join("profiles/qir-runner-adaptive-v1.json"))
            .expect("load profile");
    profile.path = "profiles/qir-runner-adaptive-v1.json".to_string();
    let model_contents =
        fs::read_to_string(root.join("models/qdk-gate-based-v1.json")).expect("read model");
    let policy_contents =
        fs::read_to_string(root.join("policies/qdk-reference-v1.json")).expect("read policy");
    let source_hash = ketline::evidence::sha256(source.as_bytes());
    let kir_hash =
        ketline::evidence::sha256(ketline::build_kir(&source).expect("build KIR").as_bytes());
    let qir_hash =
        ketline::evidence::sha256(ketline::build_qir(&source).expect("build QIR").as_bytes());
    let openqasm3_hash = ketline::evidence::sha256(
        ketline::build_openqasm3(&source)
            .expect("build OpenQASM")
            .as_bytes(),
    );
    let model_hash = ketline::evidence::sha256(model_contents.as_bytes());
    let estimator = json!({
        "schema": "ketline.qdk-estimate.v1",
        "status": "passed",
        "source": {"sha256": source_hash},
        "kir": {"sha256": kir_hash},
        "qir": {"sha256": qir_hash},
        "model": {"sha256": model_hash},
        "estimator": {"package": "qdk", "interface": "qdk.qre"},
        "estimates": [{"physical_qubits": 10, "runtime_ns": 20, "error": 1e-12}]
    })
    .to_string();
    let runtime = json!({
        "schema": "ketline.cross-backend-conformance.v2",
        "status": "passed",
        "seed": 4271,
        "shots": 4096,
        "backends": {"test": {"version": "1.0.0"}},
        "programs": [{
            "source": "01-bell-pair.ket",
            "source_sha256": source_hash,
            "openqasm3_sha256": openqasm3_hash,
            "qir_sha256": qir_hash,
            "shots": 4096,
            "status": "passed",
            "qiskit_aer_counts": {"00": 2048, "11": 2048},
            "qir_runner_counts": {"00": 2048, "11": 2048}
        }]
    })
    .to_string();
    ketline::evidence::generate(
        "examples/01-bell-pair.ket",
        &source,
        &program,
        &analysis,
        &profile,
        ExternalInputs {
            model: Some(ExternalEvidence {
                path: "models/qdk-gate-based-v1.json".to_string(),
                contents: model_contents,
            }),
            estimator_report: Some(ExternalEvidence {
                path: "qdk-estimate.json".to_string(),
                contents: estimator,
            }),
            resource_policy: Some(ExternalEvidence {
                path: "policies/qdk-reference-v1.json".to_string(),
                contents: policy_contents,
            }),
            runtime_result: Some(ExternalEvidence {
                path: "cross-backend-report.json".to_string(),
                contents: runtime,
            }),
        },
    )
    .expect("generate evidence")
}

fn verify_value(value: &Value) -> Result<Value, &'static str> {
    let encoded = serde_json::to_string_pretty(value).expect("encode evidence") + "\n";
    ketline::verifier::verify("evidence.json", &encoded, &repository_root())
        .map_err(|error| error.code)
}

#[test]
fn verifier_accepts_complete_evidence() {
    let report = evidence_report();
    for _ in 0..10 {
        assert_eq!(evidence_report(), report);
    }
    let verification =
        ketline::verifier::verify("evidence.json", &report, &repository_root()).expect("verify");
    assert_eq!(verification["schema"], "ketline.evidence-verification.v1");
    assert_eq!(verification["status"], "passed");
    assert_eq!(verification["checks"].as_array().unwrap().len(), 10);
}

#[test]
fn verifier_rejects_each_tampered_artifact_class() {
    let original: Value = serde_json::from_str(&evidence_report()).expect("parse evidence");
    let cases: Vec<(&str, Tamper)> = vec![
        (
            "V012",
            Box::new(|value| value["source"]["sha256"] = json!("changed")),
        ),
        (
            "V013",
            Box::new(|value| value["artifacts"]["kir"]["sha256"] = json!("changed")),
        ),
        (
            "V014",
            Box::new(|value| value["artifacts"]["qir"]["sha256"] = json!("changed")),
        ),
        (
            "V015",
            Box::new(|value| value["backend_profile"]["definition"]["version"] = json!("changed")),
        ),
        (
            "V016",
            Box::new(|value| value["model"]["report"]["version"] = json!("changed")),
        ),
        (
            "V017",
            Box::new(|value| value["estimator"]["report"]["estimates"][0]["error"] = json!(0.5)),
        ),
        (
            "V018",
            Box::new(|value| {
                value["estimated_resource_policy"]["decisions"][0]["actual"] = json!(11)
            }),
        ),
        (
            "V019",
            Box::new(|value| {
                value["runtime_result"]["report"]["programs"][0]["qir_runner_counts"]["00"] =
                    json!(1)
            }),
        ),
        (
            "V020",
            Box::new(|value| value["passes"][0]["name"] = json!("changed")),
        ),
    ];
    for (expected, change) in cases {
        let mut changed = original.clone();
        change(&mut changed);
        assert_eq!(verify_value(&changed), Err(expected));
    }
}

#[test]
fn verifier_rejects_unknown_schema_failed_status_and_missing_data() {
    let original: Value = serde_json::from_str(&evidence_report()).expect("parse evidence");
    for (expected, change) in [
        ("V010", ("schema", "ketline.evidence-report.v7")),
        ("V010", ("status", "failed")),
    ] {
        let mut changed = original.clone();
        changed[change.0] = json!(change.1);
        assert_eq!(verify_value(&changed), Err(expected));
    }
    let mut missing = original;
    missing["source"].as_object_mut().unwrap().remove("path");
    assert_eq!(verify_value(&missing), Err("V011"));

    let mut estimator_schema: Value =
        serde_json::from_str(&evidence_report()).expect("parse evidence");
    estimator_schema["estimator"]["report"]["schema"] = json!("ketline.qdk-estimate.v2");
    assert_eq!(verify_value(&estimator_schema), Err("V017"));
}

#[test]
fn verify_evidence_cli_returns_machine_readable_output() {
    let root = repository_root();
    let path = temporary_path("evidence", "json");
    fs::write(&path, evidence_report()).expect("write evidence");
    let output = Command::new(env!("CARGO_BIN_EXE_ketline"))
        .current_dir(&root)
        .args(["verify-evidence", path.to_str().unwrap()])
        .output()
        .expect("run verifier");
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("parse verification");
    assert_eq!(report["status"], "passed");
}

fn temporary_path(label: &str, extension: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!("ketline-{label}-{nonce}.{extension}"))
}
