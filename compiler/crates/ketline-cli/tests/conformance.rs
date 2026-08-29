use std::fs;
use std::path::{Path, PathBuf};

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
    assert_eq!(paths.len(), 10, "version 0.1 requires ten examples");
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
    assert!(
        paths.len() >= 20,
        "version 0.1 requires at least twenty rejection tests"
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
fn evidence_records_hashes_passes_and_contract_decisions() {
    let root = repository_root();
    let path = root.join("examples/01-bell-pair.ket");
    let source = fs::read_to_string(&path).expect("read example");
    let (program, analysis) = ketline::check_source(&source).expect("check example");
    let profile =
        ketline::profile::LoadedProfile::load(&root.join("profiles/qir-runner-adaptive-v1.json"))
            .expect("load profile");
    let model_contents = "{\"model\":\"test\"}";
    let source_hash = ketline::evidence::sha256(source.as_bytes());
    let qir_hash =
        ketline::evidence::sha256(ketline::build_qir(&source).expect("build QIR").as_bytes());
    let model_hash = ketline::evidence::sha256(model_contents.as_bytes());
    let estimator_contents = format!(
        "{{\"status\":\"passed\",\"source\":{{\"sha256\":\"{source_hash}\"}},\"qir\":{{\"sha256\":\"{qir_hash}\"}},\"model\":{{\"sha256\":\"{model_hash}\"}}}}"
    );
    let report = ketline::evidence::generate(
        "examples/01-bell-pair.ket",
        &source,
        &program,
        &analysis,
        &profile,
        Some(ketline::evidence::ExternalEvidence {
            path: "models/test.json".to_string(),
            contents: model_contents.to_string(),
        }),
        Some(ketline::evidence::ExternalEvidence {
            path: "reports/test.json".to_string(),
            contents: estimator_contents.clone(),
        }),
    )
    .expect("generate evidence");
    let repeated = ketline::evidence::generate(
        "examples/01-bell-pair.ket",
        &source,
        &program,
        &analysis,
        &profile,
        Some(ketline::evidence::ExternalEvidence {
            path: "models/test.json".to_string(),
            contents: model_contents.to_string(),
        }),
        Some(ketline::evidence::ExternalEvidence {
            path: "reports/test.json".to_string(),
            contents: estimator_contents,
        }),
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
    assert_eq!(value["passes"].as_array().unwrap().len(), 7);
    assert_eq!(value["schema"], "ketline.evidence-report.v3");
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
    assert_eq!(value["capability_decisions"].as_array().unwrap().len(), 8);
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
        None,
        Some(ketline::evidence::ExternalEvidence {
            path: "reports/mismatch.json".to_string(),
            contents: "{\"status\":\"passed\",\"source\":{\"sha256\":\"wrong\"},\"qir\":{\"sha256\":\"wrong\"}}".to_string(),
        }),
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
