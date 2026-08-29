use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::analyze::Analysis;
use crate::ast::Program;
use crate::diagnostic::Diagnostic;
use crate::profile::LoadedProfile;
use crate::resource_policy::LoadedResourcePolicy;
use crate::{emit, kir, qir};

pub struct ExternalEvidence {
    pub path: String,
    pub contents: String,
}

pub struct ExternalInputs {
    pub model: Option<ExternalEvidence>,
    pub estimator_report: Option<ExternalEvidence>,
    pub resource_policy: Option<ExternalEvidence>,
}

pub fn generate(
    source_path: &str,
    source: &str,
    program: &Program,
    analysis: &Analysis,
    profile: &LoadedProfile,
    external: ExternalInputs,
) -> Result<String, Diagnostic> {
    let ExternalInputs {
        model,
        estimator_report,
        resource_policy,
    } = external;
    let lowered = kir::lower_qir(program)?;
    let canonical_kir = kir::canonical_text(&lowered);
    let capability_decisions = profile.validate(&lowered, &profile.profile.output.format)?;
    let openqasm3 = match emit::openqasm3(program) {
        Ok(output) => Some(output),
        Err(_) if profile.profile.output.format == "qir" => None,
        Err(error) => return Err(error),
    };
    let qir = qir::emit(program)?;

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

    let effects = analysis
        .inferred_effects
        .iter()
        .map(|effect| effect.as_str())
        .collect::<Vec<_>>();

    let source_hash = sha256(source.as_bytes());
    let module_ast_text = format!(
        "ketline.module-ast.v1\noperations={}\n{source}",
        program.operation_count
    );
    let module_ast_hash = sha256(module_ast_text.as_bytes());
    let expanded_ast_hash = sha256(format!("{program:#?}").as_bytes());
    let analysis_text = serde_json::to_string(&json!({
        "effects": effects,
        "physical_allocations": analysis.resources.physical_allocations,
        "logical_allocations": analysis.resources.logical_allocations,
        "max_concurrent_qubits": analysis.resources.max_concurrent_qubits,
        "gate_count": analysis.resources.gate_count,
        "logical_gate_count": analysis.resources.logical_gate_count,
        "measurements": analysis.resources.measurements,
        "resets": analysis.resources.resets,
        "depth_upper_bound": analysis.resources.depth,
        "gate_counts": analysis.resources.gate_counts,
    }))
    .expect("analysis evidence must serialize");
    let analysis_hash = sha256(analysis_text.as_bytes());
    let contracts_text =
        serde_json::to_string(&contracts).expect("contract decisions must serialize");
    let contracts_hash = sha256(contracts_text.as_bytes());
    let capability_text =
        serde_json::to_string(&capability_decisions).expect("capability decisions must serialize");
    let capability_hash = sha256(capability_text.as_bytes());
    let kir_hash = sha256(canonical_kir.as_bytes());
    let openqasm3_hash = openqasm3.as_ref().map(|output| sha256(output.as_bytes()));
    let qir_hash = sha256(qir.as_bytes());
    let model_json = model.as_ref().map(parse_external_json).transpose()?;
    let estimator_json = estimator_report
        .as_ref()
        .map(parse_external_json)
        .transpose()?;
    validate_estimator(
        estimator_json.as_ref(),
        model_json.as_ref(),
        &source_hash,
        &qir_hash,
    )?;
    let policy_json = match (resource_policy.as_ref(), estimator_report.as_ref()) {
        (Some(policy), Some(estimator)) => {
            let loaded = LoadedResourcePolicy::from_json(policy.path.clone(), &policy.contents)?;
            Some(loaded.evaluate(&estimator.path, &estimator.contents)?)
        }
        (Some(_), None) => {
            return Err(Diagnostic::new(
                "R012",
                "a resource policy requires an estimator report",
                1,
                1,
            ));
        }
        (None, _) => None,
    };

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
            "ketline-kir-1.0",
            &kir_hash,
        ),
        pass(
            "backend_capability_validation",
            "ketline-kir-1.0",
            &kir_hash,
            "capability_decisions",
            &capability_hash,
        ),
        pass(
            "qir_emission",
            "ketline-kir-1.0",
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
                "ketline-kir-1.0",
                &kir_hash,
                "openqasm3",
                hash,
            ),
        );
    }
    if let Some(policy) = &policy_json {
        let estimator_hash = estimator_json
            .as_ref()
            .and_then(|value| value.get("sha256"))
            .and_then(Value::as_str)
            .expect("policy evaluation requires estimator evidence");
        let decisions_text = serde_json::to_string(&policy["decisions"])
            .expect("estimated resource decisions must serialize");
        passes.push(pass(
            "estimated_resource_policy",
            "estimator_report",
            estimator_hash,
            "estimated_resource_decisions",
            &sha256(decisions_text.as_bytes()),
        ));
    }

    let evidence = json!({
        "schema": "ketline.evidence-report.v5",
        "status": "passed",
        "compiler": {
            "name": "ketline",
            "version": env!("CARGO_PKG_VERSION")
        },
        "source": {
            "path": source_path,
            "sha256": source_hash
        },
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
        "capability_decisions": capability_decisions,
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
            "depth_upper_bound": analysis.resources.depth,
            "gate_counts": analysis.resources.gate_counts
        },
        "artifacts": {
            "kir": {
                "format": "ketline-kir-1.0",
                "sha256": kir_hash
            },
            "openqasm3": openqasm3_hash.map(|hash| json!({
                "format": "OpenQASM 3.0",
                "sha256": hash
            })),
            "qir": {
                "format": "QIR 1.0 adaptive_profile textual LLVM IR",
                "sha256": qir_hash
            }
        },
        "model": model_json,
        "estimator": estimator_json,
        "estimated_resource_policy": policy_json
    });
    serde_json::to_string_pretty(&evidence)
        .map(|value| value + "\n")
        .map_err(|error| Diagnostic::new("A001", format!("cannot encode evidence: {error}"), 1, 1))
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

fn parse_external_json(evidence: &ExternalEvidence) -> Result<Value, Diagnostic> {
    let value: Value = serde_json::from_str(&evidence.contents).map_err(|error| {
        Diagnostic::new(
            "A002",
            format!(
                "external evidence `{}` is not valid JSON: {error}",
                evidence.path
            ),
            1,
            1,
        )
    })?;
    Ok(json!({
        "path": evidence.path,
        "sha256": sha256(evidence.contents.as_bytes()),
        "report": value
    }))
}

fn validate_estimator(
    estimator: Option<&Value>,
    model: Option<&Value>,
    source_hash: &str,
    qir_hash: &str,
) -> Result<(), Diagnostic> {
    let Some(estimator) = estimator else {
        return Ok(());
    };
    for (pointer, expected, label) in [
        ("/report/source/sha256", source_hash, "source"),
        ("/report/qir/sha256", qir_hash, "QIR"),
    ] {
        let actual = estimator.pointer(pointer).and_then(Value::as_str);
        if actual != Some(expected) {
            return Err(Diagnostic::new(
                "A003",
                format!("the estimator {label} hash does not match the compiler input"),
                1,
                1,
            ));
        }
    }
    if estimator.pointer("/report/status").and_then(Value::as_str) != Some("passed") {
        return Err(Diagnostic::new(
            "A003",
            "the estimator report status is not passed",
            1,
            1,
        ));
    }
    if let Some(model) = model {
        let expected = model.pointer("/sha256").and_then(Value::as_str);
        let actual = estimator
            .pointer("/report/model/sha256")
            .and_then(Value::as_str);
        if actual != expected {
            return Err(Diagnostic::new(
                "A003",
                "the estimator model hash does not match the evidence model",
                1,
                1,
            ));
        }
    }
    Ok(())
}

pub fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!("{digest:x}")
}
