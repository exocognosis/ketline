use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::ast::{Program, Statement, StatementKind};
use crate::diagnostic::Diagnostic;

pub const KIR_SCHEMA: &str = "ketline.kir.v1";
pub const KIR_MAJOR: u32 = 1;
pub const KIR_MINOR: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KirVersion {
    pub major: u32,
    pub minor: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSpan {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KirContract {
    pub resource: String,
    pub max: u64,
    pub source: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KirOutput {
    pub name: String,
    pub bit: usize,
    pub source: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KirProgram {
    pub schema: String,
    pub version: KirVersion,
    pub name: String,
    pub declared_effects: Vec<String>,
    pub resource_contracts: Vec<KirContract>,
    pub logical_error_target: Option<String>,
    pub qubit_count: usize,
    pub bit_count: usize,
    pub logical_models: BTreeMap<usize, String>,
    pub operations: Vec<KirOperation>,
    pub outputs: Vec<KirOutput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum KirOperation {
    Allocate {
        qubit: usize,
        logical_model: Option<String>,
        source: SourceSpan,
    },
    Gate {
        gate: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parameters: Vec<String>,
        qubits: Vec<usize>,
        source: SourceSpan,
    },
    Measure {
        qubit: usize,
        bit: usize,
        source: SourceSpan,
    },
    Reset {
        qubit: usize,
        source: SourceSpan,
    },
    Release {
        qubit: usize,
        source: SourceSpan,
    },
    Output {
        name: String,
        bit: usize,
        source: SourceSpan,
    },
    If {
        condition: usize,
        #[serde(default = "default_true", skip_serializing_if = "is_true")]
        expected: bool,
        then_branch: Vec<KirOperation>,
        else_branch: Vec<KirOperation>,
        source: SourceSpan,
    },
}

fn default_true() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

pub fn lower_physical(program: &Program) -> Result<KirProgram, Diagnostic> {
    lower(program, false)
}

pub fn lower_qir(program: &Program) -> Result<KirProgram, Diagnostic> {
    lower(program, true)
}

fn lower(program: &Program, allow_logical: bool) -> Result<KirProgram, Diagnostic> {
    let mut lowerer = Lowerer {
        qubits: BTreeMap::new(),
        bits: BTreeMap::new(),
        logical_models: BTreeMap::new(),
        outputs: Vec::new(),
        next_qubit: 0,
        next_bit: 0,
        allow_logical,
    };
    lowerer.index(&program.statements)?;
    let operations = lowerer.statements(&program.statements)?;
    let declared_effects = program
        .effects
        .iter()
        .map(|effect| effect.as_str().to_string())
        .collect();
    let resource_contracts = program
        .contracts
        .iter()
        .map(|contract| KirContract {
            resource: contract.key.as_str().to_string(),
            max: contract.max,
            source: SourceSpan {
                line: contract.line,
                column: contract.column,
            },
        })
        .collect();
    Ok(KirProgram {
        schema: KIR_SCHEMA.to_string(),
        version: KirVersion {
            major: KIR_MAJOR,
            minor: KIR_MINOR,
        },
        name: program.name.clone(),
        declared_effects,
        resource_contracts,
        logical_error_target: program.logical_error_target.map(|value| value.to_string()),
        qubit_count: lowerer.next_qubit,
        bit_count: lowerer.next_bit,
        logical_models: lowerer.logical_models,
        operations,
        outputs: lowerer.outputs,
    })
}

struct Lowerer {
    qubits: BTreeMap<String, usize>,
    bits: BTreeMap<String, usize>,
    logical_models: BTreeMap<usize, String>,
    outputs: Vec<KirOutput>,
    next_qubit: usize,
    next_bit: usize,
    allow_logical: bool,
}

impl Lowerer {
    fn index(&mut self, statements: &[Statement]) -> Result<(), Diagnostic> {
        for statement in statements {
            match &statement.kind {
                StatementKind::Allocate {
                    name,
                    logical_model,
                } => {
                    if logical_model.is_some() && !self.allow_logical {
                        return Err(Diagnostic::new(
                            "B001",
                            "OpenQASM 3 output does not support modeled logical qubits",
                            statement.line,
                            statement.column,
                        ));
                    }
                    let index = self.next_qubit;
                    self.qubits.insert(name.clone(), index);
                    if let Some(model) = logical_model {
                        self.logical_models.insert(index, model.clone());
                    }
                    self.next_qubit += 1;
                }
                StatementKind::Measure { result, .. } => {
                    self.bits.insert(result.clone(), self.next_bit);
                    self.next_bit += 1;
                }
                StatementKind::Copy { target, source } => {
                    if let Some(index) = self.bits.get(source).copied() {
                        self.bits.insert(target.clone(), index);
                    }
                }
                StatementKind::Move { target, source } => {
                    if let Some(index) = self.qubits.get(source).copied() {
                        self.qubits.insert(target.clone(), index);
                    }
                }
                StatementKind::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    self.index(then_branch)?;
                    self.index(else_branch)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<Vec<KirOperation>, Diagnostic> {
        let mut operations = Vec::new();
        for statement in statements {
            let source = SourceSpan {
                line: statement.line,
                column: statement.column,
            };
            match &statement.kind {
                StatementKind::Allocate {
                    name,
                    logical_model,
                } => operations.push(KirOperation::Allocate {
                    qubit: self.qubits[name],
                    logical_model: logical_model.clone(),
                    source,
                }),
                StatementKind::Copy { .. }
                | StatementKind::Move { .. }
                | StatementKind::AssertType { .. } => {}
                StatementKind::Gate {
                    gate,
                    parameters,
                    qubits,
                } => operations.push(KirOperation::Gate {
                    gate: gate.clone(),
                    parameters: parameters.clone(),
                    qubits: qubits.iter().map(|name| self.qubits[name]).collect(),
                    source,
                }),
                StatementKind::Measure { result, qubit } => {
                    operations.push(KirOperation::Measure {
                        qubit: self.qubits[qubit],
                        bit: self.bits[result],
                        source,
                    });
                }
                StatementKind::Reset { qubit } => operations.push(KirOperation::Reset {
                    qubit: self.qubits[qubit],
                    source,
                }),
                StatementKind::Release { qubit } => operations.push(KirOperation::Release {
                    qubit: self.qubits[qubit],
                    source,
                }),
                StatementKind::Output { bit } => {
                    let output = KirOutput {
                        name: bit.clone(),
                        bit: self.bits[bit],
                        source,
                    };
                    operations.push(KirOperation::Output {
                        name: output.name.clone(),
                        bit: output.bit,
                        source,
                    });
                    self.outputs.push(output);
                }
                StatementKind::If {
                    condition,
                    expected,
                    then_branch,
                    else_branch,
                } => {
                    let then_branch = self.statements(then_branch)?;
                    let else_branch = self.statements(else_branch)?;
                    operations.push(KirOperation::If {
                        condition: self.bits[condition],
                        expected: *expected,
                        then_branch,
                        else_branch,
                        source,
                    });
                }
            }
        }
        Ok(operations)
    }
}

pub fn serialize(program: &KirProgram) -> Result<String, Diagnostic> {
    validate(program)?;
    serde_json::to_string_pretty(program)
        .map(|text| text + "\n")
        .map_err(|error| kir_error("K002", format!("cannot serialize KIR: {error}")))
}

pub fn parse(text: &str) -> Result<KirProgram, Diagnostic> {
    let program: KirProgram = serde_json::from_str(text)
        .map_err(|error| kir_error("K002", format!("cannot parse KIR: {error}")))?;
    validate(&program)?;
    Ok(program)
}

pub fn validate(program: &KirProgram) -> Result<(), Diagnostic> {
    if program.schema != KIR_SCHEMA {
        return Err(kir_error(
            "K002",
            format!("unknown KIR schema `{}`", program.schema),
        ));
    }
    if program.version.major != KIR_MAJOR {
        return Err(kir_error(
            "K001",
            format!(
                "unsupported KIR major version {}; expected {}",
                program.version.major, KIR_MAJOR
            ),
        ));
    }
    if program.version.minor > KIR_MINOR {
        return Err(kir_error(
            "K001",
            format!(
                "unsupported KIR minor version {}; maximum supported minor version is {}",
                program.version.minor, KIR_MINOR
            ),
        ));
    }
    let mut effects = BTreeSet::new();
    for effect in &program.declared_effects {
        if !matches!(
            effect.as_str(),
            "unitary" | "measure" | "reset" | "classical"
        ) {
            return Err(kir_error("K004", format!("unknown KIR effect `{effect}`")));
        }
        if !effects.insert(effect) {
            return Err(kir_error(
                "K004",
                format!("duplicate KIR effect `{effect}`"),
            ));
        }
    }
    for qubit in program.logical_models.keys() {
        check_qubit(*qubit, program.qubit_count)?;
    }
    validate_operations(&program.operations, program.qubit_count, program.bit_count)?;
    let mut output_names = BTreeSet::new();
    for output in &program.outputs {
        check_bit(output.bit, program.bit_count)?;
        if !output_names.insert(&output.name) {
            return Err(kir_error(
                "K004",
                format!("duplicate KIR output `{}`", output.name),
            ));
        }
    }
    Ok(())
}

fn validate_operations(
    operations: &[KirOperation],
    qubit_count: usize,
    bit_count: usize,
) -> Result<(), Diagnostic> {
    for operation in operations {
        match operation {
            KirOperation::Allocate { qubit, .. }
            | KirOperation::Reset { qubit, .. }
            | KirOperation::Release { qubit, .. } => check_qubit(*qubit, qubit_count)?,
            KirOperation::Gate {
                gate,
                parameters,
                qubits,
                ..
            } => {
                let expected = match gate.as_str() {
                    "h" | "x" | "y" | "z" | "s" | "sdg" | "t" | "tdg" | "rx" | "ry" | "rz" => 1,
                    "cx" | "cy" | "cz" => 2,
                    _ => return Err(kir_error("K004", format!("unknown KIR gate `{gate}`"))),
                };
                if qubits.len() != expected {
                    return Err(kir_error(
                        "K004",
                        format!("KIR gate `{gate}` requires {expected} qubit(s)"),
                    ));
                }
                let expected_parameters = if matches!(gate.as_str(), "rx" | "ry" | "rz") {
                    1
                } else {
                    0
                };
                if parameters.len() != expected_parameters
                    || parameters.iter().any(|value| {
                        value
                            .parse::<f64>()
                            .map_or(true, |value| !value.is_finite())
                    })
                {
                    return Err(kir_error(
                        "K004",
                        format!(
                            "KIR gate `{gate}` requires {expected_parameters} finite numeric parameter(s)"
                        ),
                    ));
                }
                let mut unique = BTreeSet::new();
                for qubit in qubits {
                    check_qubit(*qubit, qubit_count)?;
                    if !unique.insert(qubit) {
                        return Err(kir_error("K004", "duplicate KIR gate argument"));
                    }
                }
            }
            KirOperation::Measure { qubit, bit, .. } => {
                check_qubit(*qubit, qubit_count)?;
                check_bit(*bit, bit_count)?;
            }
            KirOperation::Output { bit, .. } => check_bit(*bit, bit_count)?,
            KirOperation::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                check_bit(*condition, bit_count)?;
                validate_operations(then_branch, qubit_count, bit_count)?;
                validate_operations(else_branch, qubit_count, bit_count)?;
            }
        }
    }
    Ok(())
}

fn check_qubit(qubit: usize, count: usize) -> Result<(), Diagnostic> {
    if qubit >= count {
        return Err(kir_error(
            "K003",
            format!("KIR qubit index {qubit} is outside 0..{count}"),
        ));
    }
    Ok(())
}

fn check_bit(bit: usize, count: usize) -> Result<(), Diagnostic> {
    if bit >= count {
        return Err(kir_error(
            "K003",
            format!("KIR bit index {bit} is outside 0..{count}"),
        ));
    }
    Ok(())
}

fn kir_error(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(code, message, 1, 1)
}

pub fn canonical_text(program: &KirProgram) -> String {
    serialize(program).expect("compiler-generated KIR must be valid")
}
