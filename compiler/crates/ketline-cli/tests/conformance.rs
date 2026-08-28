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
fn logical_resource_model_is_reproducible() {
    let root = repository_root();
    let source =
        fs::read_to_string(root.join("examples/03-logical-x.ket")).expect("read logical example");
    let (program, analysis) = ketline::check_source(&source).expect("check logical example");
    let model = ketline::model::ResourceModel::load(&root.join("models/toy-surface-v0.model"))
        .expect("load model");
    let target = program.logical_error_target.expect("logical error target");
    let estimate = model
        .estimate(
            analysis.resources.logical_allocations,
            analysis.resources.logical_gate_count,
            target,
        )
        .expect("estimate resources");
    assert_eq!(estimate.code_distance, 17);
    assert_eq!(estimate.physical_qubits, 578);
    assert_eq!(estimate.estimated_cycles, 17);
    assert!(estimate.logical_error_estimate <= target);

    let report = ketline::report::json(&program, &analysis, Some((&model, &estimate)));
    assert!(report.contains("\"classification\":\"estimated\""));
    assert!(report.contains("\"model\":\"toy-surface-v0\""));
    assert!(report.contains("\"logical_error_formula\""));
}

#[test]
fn bell_pair_lowers_to_expected_kir() {
    let path = repository_root().join("examples/01-bell-pair.ket");
    let source = fs::read_to_string(path).expect("read example");
    let (program, _) = ketline::check_source(&source).expect("check example");
    let kir = ketline::kir::lower_physical(&program).expect("lower KIR");
    assert_eq!(kir.qubit_count, 2);
    assert_eq!(kir.bit_count, 2);
    assert_eq!(kir.operations.len(), 4);
    assert_eq!(kir.outputs.len(), 2);
}

fn files_with_extension(directory: &Path, extension: &str) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .expect("read directory")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some(extension))
        .collect()
}
