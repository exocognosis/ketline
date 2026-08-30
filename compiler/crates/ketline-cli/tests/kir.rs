use std::fs;
use std::path::{Path, PathBuf};

use ketline::kir::KirOperation;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repository root")
}

fn examples() -> Vec<PathBuf> {
    let mut paths = fs::read_dir(repository_root().join("examples"))
        .expect("read examples")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("ket"))
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

#[test]
fn all_examples_round_trip_through_kir_1_1() {
    for path in examples() {
        let source = fs::read_to_string(&path).expect("read example");
        let text = ketline::build_kir(&source)
            .unwrap_or_else(|errors| panic!("{} failed: {errors:#?}", path.display()));
        let parsed = ketline::kir::parse(&text).expect("parse KIR");
        assert_eq!(parsed.version.major, 1);
        assert_eq!(parsed.version.minor, 1);
        assert_eq!(
            ketline::kir::serialize(&parsed).expect("serialize KIR"),
            text
        );
        let model = ketline::semantics::execute(&parsed)
            .unwrap_or_else(|error| panic!("{} failed: {error}", path.display()));
        let (_, analysis) = ketline::check_source(&source).expect("compiler check");
        let compiler_effects = analysis
            .inferred_effects
            .iter()
            .map(|effect| effect.as_str().to_string())
            .collect();
        assert_eq!(model.inferred_effects, compiler_effects);
    }
}

#[test]
fn repeated_kir_builds_are_identical() {
    let source = fs::read_to_string(repository_root().join("examples/02-teleportation.ket"))
        .expect("read example");
    let expected = ketline::build_kir(&source).expect("first build");
    for _ in 0..10 {
        assert_eq!(ketline::build_kir(&source).expect("repeat build"), expected);
    }
}

#[test]
fn unknown_major_version_fails_closed() {
    let source = fs::read_to_string(repository_root().join("examples/01-bell-pair.ket"))
        .expect("read example");
    let mut value: serde_json::Value =
        serde_json::from_str(&ketline::build_kir(&source).expect("build KIR")).expect("parse JSON");
    value["version"]["major"] = 2.into();
    let error = ketline::kir::parse(&value.to_string()).expect_err("major must fail");
    assert_eq!(error.code, "K001");
}

#[test]
fn earlier_minor_version_loads() {
    let source = fs::read_to_string(repository_root().join("examples/01-bell-pair.ket"))
        .expect("read example");
    let mut value: serde_json::Value =
        serde_json::from_str(&ketline::build_kir(&source).expect("build KIR")).expect("parse JSON");
    value["version"]["minor"] = 0.into();
    let parsed = ketline::kir::parse(&value.to_string()).expect("minor must load");
    assert_eq!(parsed.version.minor, 0);
}

#[test]
fn unknown_minor_version_fails_closed() {
    let source = fs::read_to_string(repository_root().join("examples/01-bell-pair.ket"))
        .expect("read example");
    let mut value: serde_json::Value =
        serde_json::from_str(&ketline::build_kir(&source).expect("build KIR")).expect("parse JSON");
    value["version"]["minor"] = 2.into();
    let error = ketline::kir::parse(&value.to_string()).expect_err("minor must fail");
    assert_eq!(error.code, "K001");
}

#[test]
fn unknown_operation_field_fails_closed() {
    let source = fs::read_to_string(repository_root().join("examples/01-bell-pair.ket"))
        .expect("read example");
    let mut value: serde_json::Value =
        serde_json::from_str(&ketline::build_kir(&source).expect("build KIR")).expect("parse JSON");
    value["operations"][0]["unknown"] = true.into();
    let error = ketline::kir::parse(&value.to_string()).expect_err("field must fail");
    assert_eq!(error.code, "K002");
}

#[test]
fn invalid_reference_has_stable_code() {
    let source = fs::read_to_string(repository_root().join("examples/01-bell-pair.ket"))
        .expect("read example");
    let mut program =
        ketline::kir::parse(&ketline::build_kir(&source).expect("build KIR")).expect("parse KIR");
    program.operations.push(KirOperation::Reset {
        qubit: program.qubit_count,
        source: ketline::kir::SourceSpan { line: 1, column: 1 },
    });
    let error = ketline::kir::validate(&program).expect_err("reference must fail");
    assert_eq!(error.code, "K003");
}

#[test]
fn reference_model_rejects_unsafe_release() {
    let source = fs::read_to_string(repository_root().join("examples/04-reset-release.ket"))
        .expect("read example");
    let mut program =
        ketline::kir::parse(&ketline::build_kir(&source).expect("build KIR")).expect("parse KIR");
    program
        .operations
        .retain(|operation| !matches!(operation, KirOperation::Reset { .. }));
    let error = ketline::semantics::execute(&program).expect_err("release must fail");
    assert_eq!(error.code, "S002");
}
