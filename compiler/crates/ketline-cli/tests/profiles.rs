use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ketline::diagnostic::Diagnostic;
use ketline::kir::KirProgram;
use ketline::profile::LoadedProfile;
use serde_json::json;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repository root")
}

fn program(name: &str) -> KirProgram {
    let source =
        fs::read_to_string(repository_root().join("examples").join(name)).expect("read example");
    let (program, _) = ketline::check_source(&source).expect("check example");
    ketline::kir::lower_qir(&program).expect("lower KIR")
}

fn test_profile(
    format: &str,
    gates: &[&str],
    measurement: bool,
    reset: bool,
    adaptive_control: bool,
    logical_qubits: &str,
) -> LoadedProfile {
    let contents = json!({
        "schema": "ketline.backend-profile.v1",
        "id": "test-profile",
        "version": "1.1.0",
        "kir": {"major": 1, "max_minor": 1},
        "runtime": {"name": "test", "version": "1.0.0"},
        "output": {"format": format, "profile": "test"},
        "capabilities": {
            "gates": gates,
            "decomposable_gates": [],
            "measurement": measurement,
            "reset": reset,
            "adaptive_control": adaptive_control,
            "logical_qubits": logical_qubits,
            "qubit_management": "static",
            "max_result_bits": 1024,
            "limits": {"qubits": 1024, "operations": 1000000, "depth": 1000000, "shots": 4096},
            "unsupported_features": []
        }
    })
    .to_string();
    LoadedProfile::from_json("test-profile.json".to_string(), &contents).expect("parse profile")
}

fn code(result: Result<Vec<ketline::profile::CapabilityDecision>, Diagnostic>) -> &'static str {
    result.expect_err("validation must fail").code
}

#[test]
fn checked_in_profiles_accept_all_supported_physical_examples() {
    let root = repository_root();
    let profiles = [
        (
            LoadedProfile::load(&root.join("profiles/qiskit-aer-openqasm3-v1.json"))
                .expect("load Qiskit profile"),
            "openqasm3",
        ),
        (
            LoadedProfile::load(&root.join("profiles/qir-runner-adaptive-v1.json"))
                .expect("load QIR Runner profile"),
            "qir",
        ),
    ];
    let mut paths = fs::read_dir(root.join("examples"))
        .expect("read examples")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().and_then(|item| item.to_str()) == Some("ket"))
        .filter(|path| path.file_name().and_then(|item| item.to_str()) != Some("03-logical-x.ket"))
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        let kir = program(path.file_name().unwrap().to_str().unwrap());
        for (profile, format) in &profiles {
            profile
                .validate(&kir, format)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }
}

#[test]
fn profile_decisions_and_hashes_are_deterministic() {
    let root = repository_root();
    let path = root.join("profiles/qir-runner-adaptive-v1.json");
    let first = LoadedProfile::load(&path).expect("load first profile");
    let second = LoadedProfile::load(&path).expect("load second profile");
    let kir = program("02-teleportation.ket");
    assert_eq!(first.sha256, second.sha256);
    assert_eq!(
        first.validate(&kir, "qir").expect("first validation"),
        second.validate(&kir, "qir").expect("second validation")
    );
}

#[test]
fn absent_and_unknown_profiles_fail_closed() {
    let absent = LoadedProfile::load(&repository_root().join("profiles/unknown.json"))
        .expect_err("missing profile must fail");
    assert_eq!(absent.code, "B010");

    let unknown = LoadedProfile::from_json(
        "unknown.json".to_string(),
        &json!({
            "schema": "ketline.backend-profile.v2",
            "id": "unknown",
            "version": "1.0.0",
            "kir": {"major": 1, "max_minor": 0},
            "runtime": {"name": "unknown", "version": "1"},
            "output": {"format": "qir", "profile": "test"},
            "capabilities": {
                "gates": [],
                "measurement": false,
                "reset": false,
                "adaptive_control": false,
                "logical_qubits": "unsupported"
            }
        })
        .to_string(),
    )
    .expect_err("unknown schema must fail");
    assert_eq!(unknown.code, "B011");
}

#[test]
fn output_format_mismatch_has_stable_code() {
    let profile = test_profile("qir", &["h", "cx"], true, true, true, "unsupported");
    assert_eq!(
        code(profile.validate(&program("01-bell-pair.ket"), "openqasm3")),
        "B012"
    );
}

#[test]
fn unsupported_kir_version_has_stable_code() {
    let profile = test_profile("qir", &["h", "cx"], true, true, true, "unsupported");
    let mut kir = program("01-bell-pair.ket");
    kir.version.major = 2;
    assert_eq!(code(profile.validate(&kir, "qir")), "B018");
}

#[test]
fn unsupported_gate_has_stable_code() {
    let profile = test_profile("qir", &["h", "s"], true, true, true, "unsupported");
    assert_eq!(
        code(profile.validate(&program("09-phase-chain.ket"), "qir")),
        "B013"
    );
}

#[test]
fn unsupported_reset_has_stable_code() {
    let profile = test_profile("qir", &["h"], true, false, true, "unsupported");
    assert_eq!(
        code(profile.validate(&program("04-reset-release.ket"), "qir")),
        "B014"
    );
}

#[test]
fn unsupported_measurement_has_stable_code() {
    let profile = test_profile("qir", &[], false, true, true, "unsupported");
    assert_eq!(
        code(profile.validate(&program("05-single-measure.ket"), "qir")),
        "B015"
    );
}

#[test]
fn unsupported_adaptive_control_has_stable_code() {
    let profile = test_profile("qir", &["h", "x"], true, true, false, "unsupported");
    assert_eq!(
        code(profile.validate(&program("06-conditional-x.ket"), "qir")),
        "B016"
    );
}

#[test]
fn unsupported_logical_qubit_has_stable_code() {
    let profile = test_profile("qir", &["x"], true, true, true, "unsupported");
    assert_eq!(
        code(profile.validate(&program("03-logical-x.ket"), "qir")),
        "B017"
    );
}

#[test]
fn estimator_only_profile_accepts_logical_estimator_input() {
    let profile = LoadedProfile::load(&repository_root().join("profiles/qdk-qre-qir-v1.json"))
        .expect("load QDK profile");
    let decisions = profile
        .validate(&program("03-logical-x.ket"), "qir")
        .expect("validate logical input");
    assert!(decisions.iter().any(|decision| {
        decision.capability == "logical_qubits"
            && decision.profile_value == "estimator_only"
            && decision.status == "passed"
    }));
}

#[test]
fn unsupported_program_fails_before_output_generation() {
    let root = repository_root();
    let output = temporary_output("unsupported-logical");
    let result = Command::new(env!("CARGO_BIN_EXE_ketline"))
        .args([
            "build",
            root.join("examples/03-logical-x.ket").to_str().unwrap(),
            "--emit",
            "qir",
            "--profile",
            root.join("profiles/qir-runner-adaptive-v1.json")
                .to_str()
                .unwrap(),
            "--output",
            output.to_str().unwrap(),
        ])
        .output()
        .expect("run compiler");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("B017"));
    assert!(!output.exists());
}

#[test]
fn profile_capacity_limits_fail_closed() {
    let mut profile = test_profile("qir", &["h", "cx"], true, true, true, "unsupported");
    profile.profile.capabilities.limits.qubits = 1;
    assert_eq!(
        code(profile.validate(&program("01-bell-pair.ket"), "qir")),
        "B019"
    );

    let mut profile = test_profile("qir", &["h", "cx"], true, true, true, "unsupported");
    profile.profile.capabilities.limits.operations = 1;
    assert_eq!(
        code(profile.validate(&program("01-bell-pair.ket"), "qir")),
        "B019"
    );
}

#[test]
fn unknown_profile_fails_before_output_generation() {
    let root = repository_root();
    let output = temporary_output("unknown-profile");
    let result = Command::new(env!("CARGO_BIN_EXE_ketline"))
        .args([
            "build",
            root.join("examples/01-bell-pair.ket").to_str().unwrap(),
            "--emit",
            "qir",
            "--profile",
            root.join("profiles/unknown.json").to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
        ])
        .output()
        .expect("run compiler");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("B010"));
    assert!(!output.exists());
}

fn temporary_output(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!("ketline-{label}-{nonce}.ll"))
}
