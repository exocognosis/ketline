use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::diagnostic::Diagnostic;
use crate::kir::{KirOperation, KirProgram};

pub const SCHEMA: &str = "ketline.backend-profile.v1";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BackendProfile {
    pub schema: String,
    pub id: String,
    pub version: String,
    pub kir: KirSupport,
    pub runtime: Runtime,
    pub output: Output,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KirSupport {
    pub major: u32,
    pub max_minor: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Runtime {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub format: String,
    pub profile: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    pub gates: Vec<String>,
    pub decomposable_gates: Vec<String>,
    pub measurement: bool,
    pub reset: bool,
    pub adaptive_control: bool,
    pub logical_qubits: LogicalQubitRule,
    pub qubit_management: String,
    pub max_result_bits: u64,
    pub limits: CapacityLimits,
    pub unsupported_features: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapacityLimits {
    pub qubits: u64,
    pub operations: u64,
    pub depth: u64,
    pub shots: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LogicalQubitRule {
    Unsupported,
    EstimatorOnly,
    Native,
}

impl LogicalQubitRule {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::EstimatorOnly => "estimator_only",
            Self::Native => "native",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoadedProfile {
    pub path: String,
    pub sha256: String,
    pub profile: BackendProfile,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CapabilityDecision {
    pub capability: String,
    pub requirement: String,
    pub profile_value: String,
    pub status: String,
}

impl LoadedProfile {
    pub fn load(path: &Path) -> Result<Self, Diagnostic> {
        let contents = fs::read_to_string(path).map_err(|error| {
            Diagnostic::new(
                "B010",
                format!("cannot read backend profile `{}`: {error}", path.display()),
                1,
                1,
            )
        })?;
        Self::from_json(path.to_string_lossy().into_owned(), &contents)
    }

    pub fn from_json(path: String, contents: &str) -> Result<Self, Diagnostic> {
        let profile: BackendProfile = serde_json::from_str(contents).map_err(|error| {
            Diagnostic::new(
                "B011",
                format!("backend profile `{path}` is invalid: {error}"),
                1,
                1,
            )
        })?;
        validate_shape(&profile)?;
        Ok(Self {
            path,
            sha256: sha256(contents.as_bytes()),
            profile,
        })
    }

    pub fn validate(
        &self,
        program: &KirProgram,
        requested_format: &str,
    ) -> Result<Vec<CapabilityDecision>, Diagnostic> {
        let requirements = Requirements::from_program(program);
        let supported_gates = self
            .profile
            .capabilities
            .gates
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let mut decisions = Vec::new();

        decisions.push(decision(
            "kir_version",
            &format!("{}.{}", program.version.major, program.version.minor),
            &format!(
                "major={},max_minor={}",
                self.profile.kir.major, self.profile.kir.max_minor
            ),
            program.version.major == self.profile.kir.major
                && program.version.minor <= self.profile.kir.max_minor,
            true,
        ));

        decisions.push(decision(
            "output_format",
            requested_format,
            &self.profile.output.format,
            requested_format == self.profile.output.format,
            true,
        ));
        decisions.push(decision(
            "qubit_management",
            "static",
            &self.profile.capabilities.qubit_management,
            self.profile.capabilities.qubit_management == "static",
            true,
        ));
        decisions.push(numeric_decision(
            "qubits",
            program.qubit_count as u64,
            self.profile.capabilities.limits.qubits,
        ));
        decisions.push(numeric_decision(
            "operations",
            operation_count(&program.operations),
            self.profile.capabilities.limits.operations,
        ));
        decisions.push(numeric_decision(
            "depth_upper_bound",
            quantum_depth_upper_bound(&program.operations),
            self.profile.capabilities.limits.depth,
        ));
        decisions.push(numeric_decision(
            "result_bits",
            program.bit_count as u64,
            self.profile.capabilities.max_result_bits,
        ));
        for gate in &requirements.gates {
            decisions.push(decision(
                &format!("gate:{gate}"),
                "required",
                if supported_gates.contains(gate.as_str()) {
                    "supported"
                } else {
                    "unsupported"
                },
                supported_gates.contains(gate.as_str()),
                true,
            ));
        }
        decisions.push(boolean_decision(
            "measurement",
            requirements.measurement,
            self.profile.capabilities.measurement,
        ));
        decisions.push(boolean_decision(
            "reset",
            requirements.reset,
            self.profile.capabilities.reset,
        ));
        decisions.push(boolean_decision(
            "adaptive_control",
            requirements.adaptive_control,
            self.profile.capabilities.adaptive_control,
        ));
        let logical_supported =
            self.profile.capabilities.logical_qubits != LogicalQubitRule::Unsupported;
        decisions.push(decision(
            "logical_qubits",
            if requirements.logical_qubits {
                "required"
            } else {
                "not_required"
            },
            self.profile.capabilities.logical_qubits.as_str(),
            !requirements.logical_qubits || logical_supported,
            requirements.logical_qubits,
        ));

        if let Some(failed) = decisions.iter().find(|item| item.status == "failed") {
            return Err(failed_diagnostic(failed));
        }
        Ok(decisions)
    }
}

#[derive(Default)]
struct Requirements {
    gates: BTreeSet<String>,
    measurement: bool,
    reset: bool,
    adaptive_control: bool,
    logical_qubits: bool,
}

impl Requirements {
    fn from_program(program: &KirProgram) -> Self {
        let mut requirements = Self {
            logical_qubits: !program.logical_models.is_empty(),
            ..Self::default()
        };
        requirements.collect(&program.operations);
        requirements
    }

    fn collect(&mut self, operations: &[KirOperation]) {
        for operation in operations {
            match operation {
                KirOperation::Gate { gate, .. } => {
                    self.gates.insert(gate.clone());
                }
                KirOperation::Measure { .. } => self.measurement = true,
                KirOperation::Reset { .. } => self.reset = true,
                KirOperation::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    self.adaptive_control = true;
                    self.collect(then_branch);
                    self.collect(else_branch);
                }
                KirOperation::Allocate { .. }
                | KirOperation::Release { .. }
                | KirOperation::Output { .. } => {}
            }
        }
    }
}

fn validate_shape(profile: &BackendProfile) -> Result<(), Diagnostic> {
    if profile.schema != SCHEMA {
        return Err(Diagnostic::new(
            "B011",
            format!(
                "unsupported backend profile schema `{}`; expected `{SCHEMA}`",
                profile.schema
            ),
            1,
            1,
        ));
    }
    if profile.id.is_empty()
        || profile.version.is_empty()
        || profile.runtime.name.is_empty()
        || profile.runtime.version.is_empty()
        || profile.output.profile.is_empty()
        || !matches!(profile.output.format.as_str(), "openqasm3" | "qir")
    {
        return Err(Diagnostic::new(
            "B011",
            "backend profile has an empty field or unsupported output format",
            1,
            1,
        ));
    }
    let gates = profile.capabilities.gates.iter().collect::<BTreeSet<_>>();
    let decomposable = profile
        .capabilities
        .decomposable_gates
        .iter()
        .collect::<BTreeSet<_>>();
    if gates.len() != profile.capabilities.gates.len()
        || profile.capabilities.gates.iter().any(String::is_empty)
        || decomposable.len() != profile.capabilities.decomposable_gates.len()
        || profile
            .capabilities
            .decomposable_gates
            .iter()
            .any(String::is_empty)
        || gates.iter().any(|gate| decomposable.contains(gate))
        || !matches!(
            profile.capabilities.qubit_management.as_str(),
            "static" | "dynamic"
        )
        || profile.capabilities.max_result_bits == 0
        || profile.capabilities.limits.qubits == 0
        || profile.capabilities.limits.operations == 0
        || profile.capabilities.limits.depth == 0
        || profile.capabilities.limits.shots == 0
    {
        return Err(Diagnostic::new(
            "B011",
            "backend profile gate list contains a duplicate or empty value",
            1,
            1,
        ));
    }
    Ok(())
}

fn numeric_decision(capability: &str, required: u64, supported: u64) -> CapabilityDecision {
    decision(
        capability,
        &required.to_string(),
        &supported.to_string(),
        required <= supported,
        true,
    )
}

fn operation_count(operations: &[KirOperation]) -> u64 {
    operations
        .iter()
        .map(|operation| match operation {
            KirOperation::If {
                then_branch,
                else_branch,
                ..
            } => 1 + operation_count(then_branch) + operation_count(else_branch),
            _ => 1,
        })
        .sum()
}

fn quantum_depth_upper_bound(operations: &[KirOperation]) -> u64 {
    operations
        .iter()
        .map(|operation| match operation {
            KirOperation::Gate { .. }
            | KirOperation::Measure { .. }
            | KirOperation::Reset { .. } => 1,
            KirOperation::If {
                then_branch,
                else_branch,
                ..
            } => quantum_depth_upper_bound(then_branch).max(quantum_depth_upper_bound(else_branch)),
            _ => 0,
        })
        .sum()
}

fn boolean_decision(capability: &str, required: bool, supported: bool) -> CapabilityDecision {
    decision(
        capability,
        if required { "required" } else { "not_required" },
        if supported {
            "supported"
        } else {
            "unsupported"
        },
        !required || supported,
        required,
    )
}

fn decision(
    capability: &str,
    requirement: &str,
    profile_value: &str,
    passed: bool,
    required: bool,
) -> CapabilityDecision {
    CapabilityDecision {
        capability: capability.to_string(),
        requirement: requirement.to_string(),
        profile_value: profile_value.to_string(),
        status: if !required {
            "not_required"
        } else if passed {
            "passed"
        } else {
            "failed"
        }
        .to_string(),
    }
}

fn failed_diagnostic(decision: &CapabilityDecision) -> Diagnostic {
    let (code, message) = if decision.capability == "kir_version" {
        (
            "B018",
            format!(
                "backend profile KIR range `{}` does not support KIR `{}`",
                decision.profile_value, decision.requirement
            ),
        )
    } else if decision.capability == "output_format" {
        (
            "B012",
            format!(
                "backend profile output `{}` does not support requested output `{}`",
                decision.profile_value, decision.requirement
            ),
        )
    } else if let Some(gate) = decision.capability.strip_prefix("gate:") {
        (
            "B013",
            format!("backend profile does not support required gate `{gate}`"),
        )
    } else if matches!(
        decision.capability.as_str(),
        "qubits" | "operations" | "depth_upper_bound" | "result_bits"
    ) {
        (
            "B019",
            format!(
                "program requires {} {}, which exceeds the profile limit {}",
                decision.requirement, decision.capability, decision.profile_value
            ),
        )
    } else {
        match decision.capability.as_str() {
            "reset" => ("B014", "backend profile does not support reset".to_string()),
            "measurement" => (
                "B015",
                "backend profile does not support measurement".to_string(),
            ),
            "adaptive_control" => (
                "B016",
                "backend profile does not support adaptive control".to_string(),
            ),
            "logical_qubits" => (
                "B017",
                "backend profile does not support modeled logical qubits".to_string(),
            ),
            "qubit_management" => (
                "B020",
                "backend profile does not support static qubit management".to_string(),
            ),
            _ => (
                "B011",
                format!("unknown capability decision `{}`", decision.capability),
            ),
        }
    };
    Diagnostic::new(code, message, 1, 1)
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!("{digest:x}")
}
