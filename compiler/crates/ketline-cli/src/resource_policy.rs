use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::diagnostic::Diagnostic;

const POLICY_SCHEMA: &str = "ketline.estimated-resource-policy.v1";
const REPORT_SCHEMA: &str = "ketline.estimated-resource-policy-report.v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ResourcePolicy {
    pub schema: String,
    pub id: String,
    pub version: String,
    pub estimator: EstimatorRequirement,
    pub selection: String,
    pub unknown_value: String,
    pub limits: EstimatedLimits,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EstimatorRequirement {
    pub package: String,
    pub interface: String,
    pub model_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EstimatedLimits {
    pub physical_qubits: u64,
    pub runtime_ns: u64,
    pub error: f64,
}

#[derive(Clone, Debug)]
pub struct LoadedResourcePolicy {
    pub path: String,
    pub sha256: String,
    pub policy: ResourcePolicy,
}

impl LoadedResourcePolicy {
    pub fn from_json(path: String, contents: &str) -> Result<Self, Diagnostic> {
        let policy: ResourcePolicy = serde_json::from_str(contents).map_err(|error| {
            Diagnostic::new(
                "R011",
                format!("resource policy `{path}` is not valid: {error}"),
                1,
                1,
            )
        })?;
        validate_policy(&policy)?;
        Ok(Self {
            path,
            sha256: sha256(contents.as_bytes()),
            policy,
        })
    }

    pub fn evaluate(
        &self,
        estimator_path: &str,
        estimator_contents: &str,
    ) -> Result<Value, Diagnostic> {
        let report: Value = serde_json::from_str(estimator_contents).map_err(|error| {
            Diagnostic::new(
                "R012",
                format!("estimator report `{estimator_path}` is not valid JSON: {error}"),
                1,
                1,
            )
        })?;
        let canonical_estimator = serde_json::to_string_pretty(&report)
            .expect("estimator report JSON must serialize")
            + "\n";
        validate_estimator_identity(&self.policy, &report)?;

        let estimates = report
            .get("estimates")
            .and_then(Value::as_array)
            .ok_or_else(|| unknown("estimates"))?;
        let estimate = estimates.first().ok_or_else(|| unknown("estimates[0]"))?;
        let physical_qubits = estimate
            .get("physical_qubits")
            .and_then(Value::as_u64)
            .ok_or_else(|| unknown("physical_qubits"))?;
        let runtime_ns = estimate
            .get("runtime_ns")
            .and_then(Value::as_u64)
            .ok_or_else(|| unknown("runtime_ns"))?;
        let error = estimate
            .get("error")
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite())
            .ok_or_else(|| unknown("error"))?;

        let decisions = vec![
            decision(
                "physical_qubits",
                json!(physical_qubits),
                json!(self.policy.limits.physical_qubits),
            ),
            decision(
                "runtime_ns",
                json!(runtime_ns),
                json!(self.policy.limits.runtime_ns),
            ),
            decision("error", json!(error), json!(self.policy.limits.error)),
        ];

        if physical_qubits > self.policy.limits.physical_qubits {
            return Err(exceeded(
                "R013",
                "physical_qubits",
                physical_qubits,
                self.policy.limits.physical_qubits,
            ));
        }
        if runtime_ns > self.policy.limits.runtime_ns {
            return Err(exceeded(
                "R014",
                "runtime_ns",
                runtime_ns,
                self.policy.limits.runtime_ns,
            ));
        }
        if error > self.policy.limits.error {
            return Err(Diagnostic::new(
                "R015",
                format!(
                    "estimated resource `error` is {error}, which exceeds the policy limit {}",
                    self.policy.limits.error
                ),
                1,
                1,
            ));
        }

        Ok(json!({
            "schema": REPORT_SCHEMA,
            "status": "passed",
            "policy": {
                "path": self.path,
                "sha256": self.sha256,
                "definition": self.policy
            },
            "estimator_report": {
                "path": estimator_path,
                "sha256": sha256(canonical_estimator.as_bytes())
            },
            "selected_estimate": {
                "index": 0,
                "selection": self.policy.selection,
                "classification": "estimated",
                "physical_qubits": physical_qubits,
                "runtime_ns": runtime_ns,
                "error": error
            },
            "decisions": decisions
        }))
    }
}

fn validate_policy(policy: &ResourcePolicy) -> Result<(), Diagnostic> {
    if policy.schema != POLICY_SCHEMA
        || policy.id.trim().is_empty()
        || policy.version.trim().is_empty()
        || policy.estimator.package.trim().is_empty()
        || policy.estimator.interface.trim().is_empty()
        || policy.estimator.model_sha256.len() != 64
        || !policy
            .estimator
            .model_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || policy.selection != "first"
        || policy.unknown_value != "reject"
        || policy.limits.physical_qubits == 0
        || policy.limits.runtime_ns == 0
        || !policy.limits.error.is_finite()
        || !(0.0..=1.0).contains(&policy.limits.error)
    {
        return Err(Diagnostic::new(
            "R011",
            "the resource policy schema or value is unsupported",
            1,
            1,
        ));
    }
    Ok(())
}

fn validate_estimator_identity(policy: &ResourcePolicy, report: &Value) -> Result<(), Diagnostic> {
    if report.get("status").and_then(Value::as_str) != Some("passed") {
        return Err(Diagnostic::new(
            "R016",
            "the estimator report status is not passed",
            1,
            1,
        ));
    }
    let package = report.pointer("/estimator/package").and_then(Value::as_str);
    let interface = report
        .pointer("/estimator/interface")
        .and_then(Value::as_str);
    if package != Some(&policy.estimator.package) || interface != Some(&policy.estimator.interface)
    {
        return Err(Diagnostic::new(
            "R016",
            "the estimator package or interface does not match the resource policy",
            1,
            1,
        ));
    }
    let model_hash = report.pointer("/model/sha256").and_then(Value::as_str);
    if model_hash != Some(&policy.estimator.model_sha256) {
        return Err(Diagnostic::new(
            "R016",
            "the estimator model hash does not match the resource policy",
            1,
            1,
        ));
    }
    Ok(())
}

fn unknown(resource: &str) -> Diagnostic {
    Diagnostic::new(
        "R012",
        format!("required estimated resource `{resource}` is unknown"),
        1,
        1,
    )
}

fn exceeded(code: &'static str, resource: &str, actual: u64, limit: u64) -> Diagnostic {
    Diagnostic::new(
        code,
        format!(
            "estimated resource `{resource}` is {actual}, which exceeds the policy limit {limit}"
        ),
        1,
        1,
    )
}

fn decision(resource: &str, actual: Value, limit: Value) -> Value {
    json!({
        "resource": resource,
        "classification": "estimated",
        "actual": actual,
        "operator": "<=",
        "limit": limit,
        "status": "passed"
    })
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!("{digest:x}")
}
