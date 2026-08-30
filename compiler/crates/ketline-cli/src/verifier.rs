use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::diagnostic::Diagnostic;
use crate::evidence::{self, ExternalEvidence};
use crate::profile::LoadedProfile;
use crate::resource_policy::LoadedResourcePolicy;

const EVIDENCE_SCHEMA: &str = "ketline.evidence-report.v8";

pub fn verify(
    evidence_path: &str,
    contents: &str,
    base_directory: &Path,
) -> Result<Value, Diagnostic> {
    let report: Value = serde_json::from_str(contents)
        .map_err(|error| diagnostic("V010", format!("evidence is not valid JSON: {error}")))?;
    if report["schema"] != EVIDENCE_SCHEMA || report["status"] != "passed" {
        return Err(diagnostic(
            "V010",
            "the evidence schema or status is unsupported",
        ));
    }

    let source_path = required_string(&report, "/source/path")?;
    let source_file = resolve(base_directory, source_path);
    let source = fs::read_to_string(&source_file).map_err(|error| {
        diagnostic(
            "V012",
            format!("cannot read evidence source `{source_path}`: {error}"),
        )
    })?;
    require_hash(
        &report,
        "/source/sha256",
        &evidence::sha256(source.as_bytes()),
        "V012",
        "source",
    )?;
    let (program, analysis) = crate::check_source(&source).map_err(|_| {
        diagnostic(
            "V012",
            "the evidence source does not pass the recorded compiler checks",
        )
    })?;
    let lowered = crate::kir::lower_qir(&program)
        .map_err(|_| diagnostic("V013", "the evidence KIR cannot be rebuilt"))?;
    let kir = crate::kir::canonical_text(&lowered);
    require_hash(
        &report,
        "/artifacts/kir/sha256",
        &evidence::sha256(kir.as_bytes()),
        "V013",
        "KIR",
    )?;
    let qir = crate::qir::emit(&program)
        .map_err(|_| diagnostic("V014", "the evidence QIR cannot be rebuilt"))?;
    require_hash(
        &report,
        "/artifacts/qir/sha256",
        &evidence::sha256(qir.as_bytes()),
        "V014",
        "QIR",
    )?;
    let openqasm3 = crate::emit::openqasm3(&program).ok();
    match (&report["artifacts"]["openqasm3"], openqasm3.as_ref()) {
        (Value::Null, None) => {}
        (artifact, Some(output)) => require_hash_value(
            artifact,
            "sha256",
            &evidence::sha256(output.as_bytes()),
            "V014",
            "OpenQASM 3",
        )?,
        _ => return Err(diagnostic("V014", "the OpenQASM 3 artifact state changed")),
    }

    let profile_path = required_string(&report, "/backend_profile/path")?;
    let profile_file = resolve(base_directory, profile_path);
    let mut profile = LoadedProfile::load(&profile_file)
        .map_err(|_| diagnostic("V015", "the backend profile cannot be loaded"))?;
    profile.path = profile_path.to_string();
    require_hash(
        &report,
        "/backend_profile/sha256",
        &profile.sha256,
        "V015",
        "backend profile",
    )?;
    let profile_definition = serde_json::to_value(&profile.profile)
        .map_err(|_| diagnostic("V015", "the backend profile cannot be encoded"))?;
    if report["backend_profile"]["definition"] != profile_definition {
        return Err(diagnostic("V015", "the backend profile definition changed"));
    }

    let _model = external_file(&report, "model", base_directory, "V016", "model")?;
    let estimator = embedded_external(&report, "estimator", "V017", "estimator")?;
    validate_estimator_links(&report, estimator.as_ref())?;

    if !report["estimated_resource_policy"].is_null() {
        let policy_path = required_string(&report, "/estimated_resource_policy/policy/path")?;
        let policy_file = resolve(base_directory, policy_path);
        let policy_contents = fs::read_to_string(&policy_file)
            .map_err(|_| diagnostic("V018", "the resource policy cannot be loaded"))?;
        let loaded = LoadedResourcePolicy::from_json(policy_path.to_string(), &policy_contents)
            .map_err(|_| diagnostic("V018", "the resource policy is invalid"))?;
        let estimator = estimator
            .as_ref()
            .ok_or_else(|| diagnostic("V018", "the resource policy has no estimator report"))?;
        let expected = loaded
            .evaluate(&estimator.path, &estimator.contents)
            .map_err(|_| diagnostic("V018", "the resource policy decision cannot be reproduced"))?;
        if report["estimated_resource_policy"] != expected {
            return Err(diagnostic(
                "V018",
                "the resource policy hash or decision changed",
            ));
        }
    }

    let runtime = embedded_external(&report, "runtime_result", "V019", "runtime result")?;
    let execution = validate_runtime_links(&report, source_path, runtime.as_ref())?;
    let expected = rebuild_report(
        source_path,
        &source,
        &program,
        &analysis,
        &profile,
        &report,
        execution,
    )?;
    if report != expected {
        return Err(diagnostic(
            "V020",
            "compiler passes, decisions, settings, or metadata changed",
        ));
    }

    Ok(json!({
        "schema": "ketline.evidence-verification.v1",
        "status": "passed",
        "evidence": {
            "path": evidence_path,
            "sha256": evidence::sha256(contents.as_bytes())
        },
        "checks": [
            "schema_and_status",
            "source",
            "kir",
            "outputs",
            "backend_profile",
            "model",
            "estimator",
            "resource_policy",
            "runtime_result",
            "passes_and_decisions"
        ]
    }))
}

fn external_file(
    report: &Value,
    field: &str,
    base_directory: &Path,
    code: &'static str,
    label: &str,
) -> Result<Option<ExternalEvidence>, Diagnostic> {
    if report[field].is_null() {
        return Ok(None);
    }
    let path = report[field]["path"]
        .as_str()
        .ok_or_else(|| diagnostic("V011", format!("{label} path is missing")))?;
    let contents = fs::read_to_string(resolve(base_directory, path))
        .map_err(|_| diagnostic(code, format!("the {label} file cannot be loaded")))?;
    require_hash_value(
        &report[field],
        "sha256",
        &evidence::sha256(contents.as_bytes()),
        code,
        label,
    )?;
    let definition: Value = serde_json::from_str(&contents)
        .map_err(|_| diagnostic(code, format!("the {label} file is invalid JSON")))?;
    if field == "model" && definition["schema"] != "ketline.qdk-resource-model.v1" {
        return Err(diagnostic(code, "the model schema is unsupported"));
    }
    if report[field]["report"] != definition {
        return Err(diagnostic(code, format!("the {label} definition changed")));
    }
    Ok(Some(ExternalEvidence {
        path: path.to_string(),
        contents,
    }))
}

fn embedded_external(
    report: &Value,
    field: &str,
    code: &'static str,
    label: &str,
) -> Result<Option<ExternalEvidence>, Diagnostic> {
    if report[field].is_null() {
        return Ok(None);
    }
    let path = report[field]["path"]
        .as_str()
        .ok_or_else(|| diagnostic("V011", format!("{label} path is missing")))?;
    let value = report[field]
        .get("report")
        .ok_or_else(|| diagnostic("V011", format!("{label} data is missing")))?;
    let contents = evidence::canonical_json(value)
        .map_err(|_| diagnostic(code, format!("the {label} data cannot be encoded")))?;
    require_hash_value(
        &report[field],
        "sha256",
        &evidence::sha256(contents.as_bytes()),
        code,
        label,
    )?;
    Ok(Some(ExternalEvidence {
        path: path.to_string(),
        contents,
    }))
}

fn validate_estimator_links(
    report: &Value,
    estimator: Option<&ExternalEvidence>,
) -> Result<(), Diagnostic> {
    let Some(estimator) = estimator else {
        return Ok(());
    };
    let value: Value = serde_json::from_str(&estimator.contents)
        .map_err(|_| diagnostic("V017", "the estimator data is invalid"))?;
    if value["schema"] != "ketline.qdk-estimate.v1" || value["status"] != "passed" {
        return Err(diagnostic(
            "V017",
            "the estimator schema or status is unsupported",
        ));
    }
    for (pointer, expected) in [
        ("/source/sha256", &report["source"]["sha256"]),
        ("/kir/sha256", &report["artifacts"]["kir"]["sha256"]),
        ("/qir/sha256", &report["artifacts"]["qir"]["sha256"]),
    ] {
        if value.pointer(pointer) != Some(expected) {
            return Err(diagnostic("V017", "an estimator artifact link changed"));
        }
    }
    if !report["model"].is_null() && value["model"]["sha256"] != report["model"]["sha256"] {
        return Err(diagnostic("V017", "the estimator model link changed"));
    }
    Ok(())
}

fn validate_runtime_links(
    report: &Value,
    source_path: &str,
    runtime: Option<&ExternalEvidence>,
) -> Result<Option<Value>, Diagnostic> {
    let Some(runtime) = runtime else {
        return Ok(None);
    };
    let value: Value = serde_json::from_str(&runtime.contents)
        .map_err(|_| diagnostic("V019", "the runtime-result data is invalid"))?;
    if value["status"] != "passed" {
        return Err(diagnostic(
            "V019",
            "the runtime-result status is not passed",
        ));
    }
    let source_name = Path::new(source_path)
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| diagnostic("V019", "the runtime-result source is invalid"))?;
    let program = value["programs"]
        .as_array()
        .and_then(|programs| {
            programs
                .iter()
                .find(|program| program["source"].as_str() == Some(source_name))
        })
        .ok_or_else(|| diagnostic("V019", "the runtime-result program is missing"))?;
    if program["status"] != "passed"
        || program["source_sha256"] != report["source"]["sha256"]
        || program["qir_sha256"] != report["artifacts"]["qir"]["sha256"]
        || program["openqasm3_sha256"] != report["artifacts"]["openqasm3"]["sha256"]
    {
        return Err(diagnostic("V019", "a runtime-result artifact link changed"));
    }
    Ok(Some(json!({
        "status": "passed",
        "report_sha256": report["runtime_result"]["sha256"],
        "source": source_name,
        "seed": value["seed"],
        "shots": program["shots"],
        "backends": value["backends"]
    })))
}

fn rebuild_report(
    source_path: &str,
    source: &str,
    program: &crate::ast::Program,
    analysis: &crate::analyze::Analysis,
    profile: &LoadedProfile,
    report: &Value,
    execution: Option<Value>,
) -> Result<Value, Diagnostic> {
    let lowered = crate::kir::lower_qir(program)
        .map_err(|_| diagnostic("V020", "KIR lowering decisions cannot be reproduced"))?;
    let kir = crate::kir::canonical_text(&lowered);
    let kir_hash = evidence::sha256(kir.as_bytes());
    let qir = crate::qir::emit(program)
        .map_err(|_| diagnostic("V020", "QIR output cannot be reproduced"))?;
    let qir_hash = evidence::sha256(qir.as_bytes());
    let openqasm3_hash = crate::emit::openqasm3(program)
        .ok()
        .map(|output| evidence::sha256(output.as_bytes()));
    let source_hash = evidence::sha256(source.as_bytes());
    let module_ast_text = format!(
        "ketline.module-ast.v1\noperations={}\n{source}",
        program.operation_count
    );
    let module_ast_hash = evidence::sha256(module_ast_text.as_bytes());
    let expanded_ast_hash = evidence::sha256(format!("{program:#?}").as_bytes());
    let effects = analysis
        .inferred_effects
        .iter()
        .map(|effect| effect.as_str())
        .collect::<Vec<_>>();
    let analysis_value = json!({
        "effects": effects,
        "physical_allocations": analysis.resources.physical_allocations,
        "logical_allocations": analysis.resources.logical_allocations,
        "max_concurrent_qubits": analysis.resources.max_concurrent_qubits,
        "gate_count": analysis.resources.gate_count,
        "logical_gate_count": analysis.resources.logical_gate_count,
        "measurements": analysis.resources.measurements,
        "resets": analysis.resources.resets,
        "branches": analysis.resources.branches,
        "depth_upper_bound": analysis.resources.depth,
        "gate_counts": analysis.resources.gate_counts,
    });
    let analysis_hash = evidence::sha256(
        serde_json::to_string(&analysis_value)
            .expect("analysis verification must serialize")
            .as_bytes(),
    );
    let contracts = analysis
        .contract_decisions
        .iter()
        .map(|decision| {
            json!({
                "resource": decision.resource,
                "actual": decision.actual,
                "limit": decision.limit,
                "status": if decision.passed { "passed" } else { "failed" },
                "source": {"line": decision.line, "column": decision.column}
            })
        })
        .collect::<Vec<_>>();
    let contracts_hash = evidence::sha256(
        serde_json::to_string(&contracts)
            .expect("contract verification must serialize")
            .as_bytes(),
    );
    let capabilities = profile
        .validate(&lowered, &profile.profile.output.format)
        .map_err(|_| diagnostic("V020", "capability decisions cannot be reproduced"))?;
    let capability_hash = evidence::sha256(
        serde_json::to_string(&capabilities)
            .expect("capability verification must serialize")
            .as_bytes(),
    );
    let mut passes = vec![
        pass(
            "parse",
            "source",
            &source_hash,
            "module_ast",
            &module_ast_hash,
        ),
        pass(
            "source_expansion",
            "module_ast",
            &module_ast_hash,
            "expanded_ast",
            &expanded_ast_hash,
        ),
        pass(
            "static_analysis",
            "expanded_ast",
            &expanded_ast_hash,
            "typed_ast",
            &analysis_hash,
        ),
        pass(
            "resource_contracts",
            "typed_ast",
            &analysis_hash,
            "contract_decisions",
            &contracts_hash,
        ),
        pass(
            "kir_lowering",
            "typed_ast",
            &analysis_hash,
            "ketline-kir-1.1",
            &kir_hash,
        ),
        pass(
            "backend_capability_validation",
            "ketline-kir-1.1",
            &kir_hash,
            "capability_decisions",
            &capability_hash,
        ),
        pass(
            "qir_emission",
            "ketline-kir-1.1",
            &kir_hash,
            "qir-1.0",
            &qir_hash,
        ),
    ];
    if let Some(hash) = &openqasm3_hash {
        passes.insert(
            passes.len() - 1,
            pass(
                "openqasm3_emission",
                "ketline-kir-1.1",
                &kir_hash,
                "openqasm3",
                hash,
            ),
        );
    }
    if !report["estimated_resource_policy"].is_null() {
        let decisions_hash = evidence::sha256(
            serde_json::to_string(&report["estimated_resource_policy"]["decisions"])
                .expect("policy verification must serialize")
                .as_bytes(),
        );
        passes.push(pass(
            "estimated_resource_policy",
            "estimator_report",
            required_string(report, "/estimator/sha256")?,
            "estimated_resource_decisions",
            &decisions_hash,
        ));
    }
    if !report["runtime_result"].is_null() {
        let bundle = serde_json::to_string(&json!({
            "openqasm3": openqasm3_hash.as_deref(),
            "qir": qir_hash
        }))
        .expect("runtime verification must serialize");
        passes.push(pass(
            "runtime_execution",
            "emitted_outputs",
            &evidence::sha256(bundle.as_bytes()),
            "runtime_result",
            required_string(report, "/runtime_result/sha256")?,
        ));
    }
    let warnings = if report["runtime_result"].is_null() {
        vec!["runtime_result_not_provided"]
    } else {
        Vec::new()
    };

    Ok(json!({
        "schema": "ketline.evidence-report.v8",
        "status": "passed",
        "compiler": {"name": "ketline", "version": env!("CARGO_PKG_VERSION")},
        "source": {"path": source_path, "sha256": source_hash},
        "operation": program.name,
        "source_expansion": {
            "strategy": "static_inline_and_unroll",
            "operation_count": program.operation_count,
            "expanded_call_count": program.expanded_call_count,
            "expanded_loop_iterations": program.expanded_loop_iterations,
            "fixed_collection_count": program.fixed_collection_count
        },
        "passes": passes,
        "resource_contracts": contracts,
        "backend_profile": {
            "path": profile.path,
            "sha256": profile.sha256,
            "definition": profile.profile
        },
        "capability_decisions": capabilities,
        "analysis": {
            "effects": effects,
            "classification": "exact_except_depth_upper_bound",
            "physical_allocations": analysis.resources.physical_allocations,
            "logical_allocations": analysis.resources.logical_allocations,
            "max_concurrent_qubits": analysis.resources.max_concurrent_qubits,
            "gate_count": analysis.resources.gate_count,
            "logical_gate_count": analysis.resources.logical_gate_count,
            "measurements": analysis.resources.measurements,
            "resets": analysis.resources.resets,
            "branches": analysis.resources.branches,
            "depth_upper_bound": analysis.resources.depth,
            "gate_counts": analysis.resources.gate_counts
        },
        "artifacts": {
            "kir": {"format": "ketline-kir-1.1", "sha256": kir_hash},
            "openqasm3": openqasm3_hash.map(|hash| json!({
                "format": "OpenQASM 3.0", "sha256": hash
            })),
            "qir": {
                "format": "QIR 1.0 adaptive_profile textual LLVM IR",
                "sha256": qir_hash
            }
        },
        "model": report["model"],
        "estimator": report["estimator"],
        "estimated_resource_policy": report["estimated_resource_policy"],
        "runtime_result": report["runtime_result"],
        "execution": execution,
        "warnings": warnings
    }))
}

fn pass(name: &str, input: &str, input_sha256: &str, output: &str, output_sha256: &str) -> Value {
    json!({
        "name": name,
        "version": "1",
        "input": {"artifact": input, "sha256": input_sha256},
        "output": {"artifact": output, "sha256": output_sha256},
        "status": "passed"
    })
}

fn required_string<'a>(report: &'a Value, pointer: &str) -> Result<&'a str, Diagnostic> {
    report
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or_else(|| diagnostic("V011", format!("required field `{pointer}` is missing")))
}

fn require_hash(
    report: &Value,
    pointer: &str,
    expected: &str,
    code: &'static str,
    label: &str,
) -> Result<(), Diagnostic> {
    if report.pointer(pointer).and_then(Value::as_str) != Some(expected) {
        return Err(diagnostic(code, format!("the {label} hash changed")));
    }
    Ok(())
}

fn require_hash_value(
    value: &Value,
    field: &str,
    expected: &str,
    code: &'static str,
    label: &str,
) -> Result<(), Diagnostic> {
    if value[field].as_str() != Some(expected) {
        return Err(diagnostic(code, format!("the {label} hash changed")));
    }
    Ok(())
}

fn resolve(base_directory: &Path, path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base_directory.join(path)
    }
}

fn diagnostic(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(code, message, 1, 1)
}
