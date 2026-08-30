use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repository root")
}

#[test]
fn all_examples_pass_static_checks() {
    let examples = repository_root().join("examples");
    let mut paths = files_with_extension(&examples, "ket");
    assert_eq!(
        paths.len(),
        28,
        "version 1.1 requires twenty-eight examples"
    );
    paths.sort();
    for path in paths {
        let source = fs::read_to_string(&path).expect("read example");
        if let Err(diagnostics) = ketline::check_source(&source) {
            panic!("{} failed: {diagnostics:#?}", path.display());
        }
    }
}

#[test]
fn physical_examples_emit_openqasm3() {
    let examples = repository_root().join("examples");
    let mut paths = files_with_extension(&examples, "ket");
    paths.sort();
    for path in paths {
        if path.file_name().and_then(|name| name.to_str()) == Some("03-logical-x.ket") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("read example");
        let output = ketline::build_openqasm3(&source)
            .unwrap_or_else(|diagnostics| panic!("{} failed: {diagnostics:#?}", path.display()));
        assert!(output.starts_with("OPENQASM 3.0;"));
    }
}

#[test]
fn all_examples_emit_qir() {
    let examples = repository_root().join("examples");
    let mut paths = files_with_extension(&examples, "ket");
    paths.sort();
    for path in paths {
        let source = fs::read_to_string(&path).expect("read example");
        let output = ketline::build_qir(&source)
            .unwrap_or_else(|diagnostics| panic!("{} failed: {diagnostics:#?}", path.display()));
        assert!(output.contains("qir_profiles\"=\"adaptive_profile"));
        assert!(output.contains("define i64 @ENTRYPOINT__"));
    }
}

#[test]
fn qir_output_is_deterministic() {
    let path = repository_root().join("examples/02-teleportation.ket");
    let source = fs::read_to_string(path).expect("read example");
    let first = ketline::build_qir(&source).expect("first QIR build");
    let second = ketline::build_qir(&source).expect("second QIR build");
    assert_eq!(first, second);
}

#[test]
fn rejection_suite_returns_expected_codes() {
    let reject = repository_root().join("tests/reject");
    let mut paths = files_with_extension(&reject, "ket");
    assert_eq!(
        paths.len(),
        50,
        "version 1.0 requires fifty rejection tests"
    );
    paths.sort();
    for path in paths {
        let source = fs::read_to_string(&path).expect("read rejection test");
        let first = source.lines().next().unwrap_or("");
        let (mode, expected) = if let Some(code) = first.strip_prefix("// expect-build: ") {
            ("build", code.trim())
        } else if let Some(code) = first.strip_prefix("// expect: ") {
            ("check", code.trim())
        } else {
            panic!("{} has no expectation", path.display());
        };
        let diagnostics = if mode == "build" {
            ketline::build_openqasm3(&source).expect_err("test must fail")
        } else {
            ketline::check_source(&source).expect_err("test must fail")
        };
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == expected),
            "{} expected {expected}, got {diagnostics:#?}",
            path.display()
        );
    }
}

#[test]
fn openqasm_output_is_deterministic() {
    let path = repository_root().join("examples/01-bell-pair.ket");
    let source = fs::read_to_string(path).expect("read example");
    let first = ketline::build_openqasm3(&source).expect("first build");
    let second = ketline::build_openqasm3(&source).expect("second build");
    assert_eq!(first, second);
}

#[test]
fn structural_resource_report_is_reproducible() {
    let root = repository_root();
    let source =
        fs::read_to_string(root.join("examples/03-logical-x.ket")).expect("read logical example");
    let (program, analysis) = ketline::check_source(&source).expect("check logical example");
    let first = ketline::report::json(&program, &analysis);
    let second = ketline::report::json(&program, &analysis);
    assert_eq!(first, second);
    assert!(first.contains("\"classification\":\"exact_except_depth_upper_bound\""));
    assert!(first.contains("\"logical_allocations\":1"));
}

#[test]
fn measurement_decrements_one_live_qubit() {
    let source = r#"operation live_qubits
effects(measure, classical)
requires(qubits <= 3)
{
    let a = allocate();
    let b = allocate();
    let ma = measure(a);
    let c = allocate();
    let d = allocate();
    let e = allocate();
    let mb = measure(b);
    let mc = measure(c);
    let md = measure(d);
    let me = measure(e);
    output(ma);
    output(mb);
    output(mc);
    output(md);
    output(me);
}
"#;
    let errors = ketline::check_source(source).expect_err("four live qubits must exceed the limit");
    assert!(errors.iter().any(|error| error.code == "R001"));
}

#[test]
fn bell_pair_lowers_to_expected_kir() {
    let path = repository_root().join("examples/01-bell-pair.ket");
    let source = fs::read_to_string(path).expect("read example");
    let (program, _) = ketline::check_source(&source).expect("check example");
    let kir = ketline::kir::lower_physical(&program).expect("lower KIR");
    assert_eq!(kir.qubit_count, 2);
    assert_eq!(kir.bit_count, 2);
    assert_eq!(kir.operations.len(), 8);
    assert_eq!(kir.outputs.len(), 2);
}

#[test]
fn calls_collections_and_loops_expand_before_analysis() {
    let root = repository_root();
    let calls = fs::read_to_string(root.join("examples/11-operation-calls.ket"))
        .expect("read calls example");
    let (program, analysis) = ketline::check_source(&calls).expect("check calls");
    assert_eq!(program.operation_count, 3);
    assert_eq!(program.expanded_call_count, 2);
    assert_eq!(analysis.resources.gate_count, 1);
    assert_eq!(analysis.resources.measurements, 1);

    let loop_source =
        fs::read_to_string(root.join("examples/13-array-loop.ket")).expect("read loop example");
    let (program, analysis) = ketline::check_source(&loop_source).expect("check loop");
    assert_eq!(program.operation_count, 1);
    assert_eq!(program.expanded_loop_iterations, 8);
    assert_eq!(program.fixed_collection_count, 2);
    assert_eq!(analysis.resources.max_concurrent_qubits, 4);
    assert_eq!(analysis.resources.gate_count, 4);
    assert_eq!(analysis.resources.measurements, 4);
    let report = ketline::report::json(&program, &analysis);
    let value: serde_json::Value = serde_json::from_str(&report).expect("parse report");
    assert_eq!(value["schema"], "ketline.resource-report.v3");
    assert_eq!(value["source_expansion"]["expanded_loop_iterations"], 8);
}

#[test]
fn zero_iteration_loop_is_valid_and_emits_no_operations() {
    let source = r#"entry operation zero_loop {
    for i in 0..0 {
        missing();
    }
}
"#;
    let (program, analysis) = ketline::check_source(source).expect("check zero loop");
    assert!(program.statements.is_empty());
    assert_eq!(analysis.resources.gate_count, 0);
}

#[test]
fn version_and_conformance_commands_are_machine_readable() {
    let root = repository_root();
    let version = Command::new(env!("CARGO_BIN_EXE_ketline"))
        .args(["version", "--json"])
        .output()
        .expect("run version command");
    assert!(version.status.success());
    let value: serde_json::Value =
        serde_json::from_slice(&version.stdout).expect("parse version JSON");
    assert_eq!(value["schema"], "ketline.version.v1");
    assert_eq!(value["version"], "1.1.0");
    assert_eq!(value["kir"], serde_json::json!({"major": 1, "minor": 1}));

    for suite in ["examples", "tests/reject"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ketline"))
            .args(["conformance", "--suite", root.join(suite).to_str().unwrap()])
            .output()
            .expect("run conformance command");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let value: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("parse conformance JSON");
        assert_eq!(value["status"], "passed");
    }
}

#[test]
fn version_0_5_expansion_is_deterministic() {
    let root = repository_root();
    for name in [
        "11-operation-calls.ket",
        "12-qubit-return.ket",
        "13-array-loop.ket",
    ] {
        let source = fs::read_to_string(root.join("examples").join(name)).expect("read example");
        let expected_kir = ketline::build_kir(&source).expect("build KIR");
        let expected_qir = ketline::build_qir(&source).expect("build QIR");
        for _ in 0..10 {
            assert_eq!(
                ketline::build_kir(&source).expect("repeat KIR"),
                expected_kir
            );
            assert_eq!(
                ketline::build_qir(&source).expect("repeat QIR"),
                expected_qir
            );
        }
    }
}

#[test]
fn version_1_1_gates_and_modifiers_lower_deterministically() {
    let source = r#"entry operation gates effects(unitary, measure, classical) {
    let a = allocate();
    let b = allocate();
    rx(0.125, a);
    ry(1.5707963267948966, a);
    rz(0.5, a);
    controlled x(a, b);
    controlled y(a, b);
    controlled z(a, b);
    adjoint s(b);
    adjoint t(b);
    adjoint h(b);
    adjoint rx(0.75, b);
    adjoint rz(0.25, b);
    let ma = measure(a);
    let mb = measure(b);
    output(ma);
    output(mb);
}
"#;
    let kir = ketline::build_kir(source).expect("build KIR");
    let qasm = ketline::build_openqasm3(source).expect("build OpenQASM");
    let qir = ketline::build_qir(source).expect("build QIR");
    assert!(kir.contains("\"minor\": 1"));
    assert!(kir.contains("\"gate\": \"cz\""));
    assert!(kir.contains("\"gate\": \"cx\""));
    assert!(kir.contains("\"gate\": \"cy\""));
    assert!(kir.contains("\"gate\": \"sdg\""));
    assert!(kir.contains("\"gate\": \"tdg\""));
    let kir_value: serde_json::Value = serde_json::from_str(&kir).expect("parse KIR");
    assert!(kir_value["operations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|operation| {
            operation["gate"] == "rz" && operation["parameters"] == serde_json::json!(["-0.25"])
        }));
    assert!(qasm.contains("ry(1.5707963267948966) q[0];"));
    assert!(qasm.contains("rx(0.125) q[0];"));
    assert!(qasm.contains("rz(0.5) q[0];"));
    assert!(qasm.contains("cx q[0], q[1];"));
    assert!(qasm.contains("cy q[0], q[1];"));
    assert!(qasm.contains("cz q[0], q[1];"));
    assert!(qasm.contains("sdg q[1];"));
    assert!(qasm.contains("tdg q[1];"));
    assert!(qasm.contains("rx(-0.75) q[1];"));
    assert!(qasm.contains("rz(-0.25) q[1];"));
    assert!(qir.contains("@__quantum__qis__ry__body(double 1.5707963267948966"));
    assert!(qir.contains("@__quantum__qis__cy__body"));
    assert!(qir.contains("@__quantum__qis__s__adj"));
    assert!(qir.contains("@__quantum__qis__t__adj"));
    assert!(qir.contains("@__quantum__qis__rz__body(double -0.25"));
    assert_eq!(kir, ketline::build_kir(source).expect("repeat KIR"));
}

#[test]
fn version_1_1_boolean_conditions_lower_to_expected_values() {
    let source = r#"entry operation boolean_conditions effects(unitary, measure, classical, reset) {
    let q0 = allocate();
    let q1 = allocate();
    let b0 = measure(q0);
    let b1 = measure(q1);
    if not b0 {
        output(b0);
    }
    if b1 == false {
        output(b1);
    }
}
"#;
    let kir = ketline::build_kir(source).expect("build KIR");
    assert_eq!(kir.matches("\"expected\": false").count(), 2);
}

#[test]
fn version_1_1_rejects_unsupported_modifiers_and_boolean_expressions() {
    let unsupported = r#"entry operation unsupported effects(unitary, reset) {
    let q = allocate();
    controlled h(q);
    reset(q);
    release(q);
}
"#;
    let diagnostics = ketline::check_source(unsupported).expect_err("modifier must fail");
    assert!(diagnostics.iter().any(|item| item.code == "P011"));

    let unsupported_adjoint = r#"entry operation unsupported_adjoint effects(unitary, reset) {
    let q = allocate();
    adjoint reset(q);
    reset(q);
    release(q);
}
"#;
    let diagnostics = ketline::check_source(unsupported_adjoint).expect_err("adjoint must fail");
    assert!(diagnostics.iter().any(|item| item.code == "P011"));

    let invalid_rotation = r#"entry operation invalid_rotation effects(unitary, reset) {
    let q = allocate();
    rx(angle, q);
    reset(q);
    release(q);
}
"#;
    let diagnostics = ketline::check_source(invalid_rotation).expect_err("rotation must fail");
    assert!(diagnostics.iter().any(|item| item.code == "P002"));

    let invalid_boolean = r#"entry operation invalid_boolean effects(measure, classical) {
    let q = allocate();
    let b = measure(q);
    if b == 1 {
        output(b);
    }
}
"#;
    let diagnostics = ketline::check_source(invalid_boolean).expect_err("condition must fail");
    assert!(diagnostics.iter().any(|item| item.code == "P012"));
}

#[test]
fn helper_loop_counts_each_call_expansion() {
    let source = r#"operation twice(q: Qubit) effects(unitary) {
    for i in 0..2 {
        x(q);
    }
}

entry operation helper_loop effects(unitary, reset) {
    let a = allocate();
    let b = allocate();
    twice(a);
    twice(b);
    reset(a);
    reset(b);
    release(a);
    release(b);
}
"#;
    let (program, analysis) = ketline::check_source(source).expect("check helper loop");
    assert_eq!(program.expanded_call_count, 2);
    assert_eq!(program.expanded_loop_iterations, 4);
    assert_eq!(analysis.resources.gate_count, 4);
}

#[test]
fn nested_non_recursive_calls_expand() {
    let source = r#"operation inner(q: Qubit) effects(unitary) {
    x(q);
}

operation outer(q: Qubit) effects(unitary) {
    inner(q);
}

entry operation nested_calls effects(unitary, reset) {
    let q = allocate();
    outer(q);
    reset(q);
    release(q);
}
"#;
    let (program, analysis) = ketline::check_source(source).expect("check nested calls");
    assert_eq!(program.operation_count, 3);
    assert_eq!(program.expanded_call_count, 2);
    assert_eq!(analysis.resources.gate_count, 1);
}

#[test]
fn evidence_records_hashes_passes_and_contract_decisions() {
    let root = repository_root();
    let path = root.join("examples/01-bell-pair.ket");
    let source = fs::read_to_string(&path).expect("read example");
    let (program, analysis) = ketline::check_source(&source).expect("check example");
    let profile =
        ketline::profile::LoadedProfile::load(&root.join("profiles/qir-runner-adaptive-v1.json"))
            .expect("load profile");
    let model_contents = "{\"schema\":\"ketline.qdk-resource-model.v1\",\"model\":\"test\"}";
    let source_hash = ketline::evidence::sha256(source.as_bytes());
    let qir_hash =
        ketline::evidence::sha256(ketline::build_qir(&source).expect("build QIR").as_bytes());
    let kir_hash =
        ketline::evidence::sha256(ketline::build_kir(&source).expect("build KIR").as_bytes());
    let model_hash = ketline::evidence::sha256(model_contents.as_bytes());
    let estimator_contents = format!(
        "{{\"schema\":\"ketline.qdk-estimate.v1\",\"status\":\"passed\",\"source\":{{\"sha256\":\"{source_hash}\"}},\"kir\":{{\"sha256\":\"{kir_hash}\"}},\"qir\":{{\"sha256\":\"{qir_hash}\"}},\"model\":{{\"sha256\":\"{model_hash}\"}}}}"
    );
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
                contents: estimator_contents.clone(),
            }),
            resource_policy: None,
            runtime_result: None,
        },
    )
    .expect("generate evidence");
    let repeated = ketline::evidence::generate(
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
            resource_policy: None,
            runtime_result: None,
        },
    )
    .expect("repeat evidence");
    assert_eq!(report, repeated);
    let value: serde_json::Value = serde_json::from_str(&report).expect("parse evidence");
    for pointer in [
        "/source/sha256",
        "/artifacts/kir/sha256",
        "/artifacts/openqasm3/sha256",
        "/artifacts/qir/sha256",
        "/model/sha256",
        "/estimator/sha256",
    ] {
        assert_eq!(
            value
                .pointer(pointer)
                .and_then(|item| item.as_str())
                .unwrap()
                .len(),
            64
        );
    }
    assert_eq!(value["passes"].as_array().unwrap().len(), 8);
    assert_eq!(value["schema"], "ketline.evidence-report.v8");
    assert!(value["passes"].as_array().unwrap().iter().all(|pass| {
        pass["input"]["sha256"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64)
            && pass["output"]["sha256"]
                .as_str()
                .is_some_and(|hash| hash.len() == 64)
    }));
    assert_eq!(value["resource_contracts"].as_array().unwrap().len(), 4);
    assert_eq!(
        value["backend_profile"]["sha256"].as_str().unwrap().len(),
        64
    );
    assert_eq!(value["capability_decisions"].as_array().unwrap().len(), 13);
    assert!(value["resource_contracts"]
        .as_array()
        .unwrap()
        .iter()
        .all(|decision| decision["status"] == "passed"));
}

#[test]
fn evidence_rejects_a_mismatched_estimator() {
    let root = repository_root();
    let source = fs::read_to_string(root.join("examples/01-bell-pair.ket")).expect("read example");
    let (program, analysis) = ketline::check_source(&source).expect("check example");
    let profile =
        ketline::profile::LoadedProfile::load(&root.join("profiles/qir-runner-adaptive-v1.json"))
            .expect("load profile");
    let error = ketline::evidence::generate(
        "examples/01-bell-pair.ket",
        &source,
        &program,
        &analysis,
        &profile,
        ketline::evidence::ExternalInputs {
            model: None,
            estimator_report: Some(ketline::evidence::ExternalEvidence {
                path: "reports/mismatch.json".to_string(),
                contents: "{\"status\":\"passed\",\"source\":{\"sha256\":\"wrong\"},\"qir\":{\"sha256\":\"wrong\"}}".to_string(),
            }),
            resource_policy: None,
            runtime_result: None,
        },
    )
    .expect_err("mismatched evidence must fail");
    assert_eq!(error.code, "A003");
}

fn files_with_extension(directory: &Path, extension: &str) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .expect("read directory")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some(extension))
        .collect()
}
