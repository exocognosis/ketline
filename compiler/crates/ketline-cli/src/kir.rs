use std::collections::BTreeMap;

use crate::ast::{Program, Statement, StatementKind};
use crate::diagnostic::Diagnostic;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KirProgram {
    pub name: String,
    pub qubit_count: usize,
    pub bit_count: usize,
    pub logical_models: BTreeMap<usize, String>,
    pub operations: Vec<KirOperation>,
    pub outputs: Vec<(String, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KirOperation {
    Gate {
        gate: String,
        qubits: Vec<usize>,
    },
    Measure {
        qubit: usize,
        bit: usize,
    },
    Reset {
        qubit: usize,
    },
    If {
        condition: usize,
        then_branch: Vec<KirOperation>,
        else_branch: Vec<KirOperation>,
    },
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
    Ok(KirProgram {
        name: program.name.clone(),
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
    outputs: Vec<(String, usize)>,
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
            match &statement.kind {
                StatementKind::Allocate { .. }
                | StatementKind::Copy { .. }
                | StatementKind::Release { .. } => {}
                StatementKind::Gate { gate, qubits } => {
                    operations.push(KirOperation::Gate {
                        gate: gate.clone(),
                        qubits: qubits.iter().map(|name| self.qubits[name]).collect(),
                    });
                }
                StatementKind::Measure { result, qubit } => {
                    operations.push(KirOperation::Measure {
                        qubit: self.qubits[qubit],
                        bit: self.bits[result],
                    });
                }
                StatementKind::Reset { qubit } => {
                    operations.push(KirOperation::Reset {
                        qubit: self.qubits[qubit],
                    });
                }
                StatementKind::Output { bit } => {
                    self.outputs.push((bit.clone(), self.bits[bit]));
                }
                StatementKind::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    let then_branch = self.statements(then_branch)?;
                    let else_branch = self.statements(else_branch)?;
                    operations.push(KirOperation::If {
                        condition: self.bits[condition],
                        then_branch,
                        else_branch,
                    });
                }
            }
        }
        Ok(operations)
    }
}

pub fn canonical_text(program: &KirProgram) -> String {
    let mut output = format!(
        "kir ketline-kir-v0\noperation {}\nqubits {}\nbits {}\n",
        program.name, program.qubit_count, program.bit_count
    );
    for (qubit, model) in &program.logical_models {
        output.push_str(&format!("logical q{qubit} model={model}\n"));
    }
    canonical_operations(&program.operations, 0, &mut output);
    for (name, bit) in &program.outputs {
        output.push_str(&format!("output {name}=c{bit}\n"));
    }
    output
}

fn canonical_operations(operations: &[KirOperation], indent: usize, output: &mut String) {
    let prefix = "  ".repeat(indent);
    for operation in operations {
        match operation {
            KirOperation::Gate { gate, qubits } => {
                let values = qubits
                    .iter()
                    .map(|qubit| format!("q{qubit}"))
                    .collect::<Vec<_>>()
                    .join(",");
                output.push_str(&format!("{prefix}gate {gate} {values}\n"));
            }
            KirOperation::Measure { qubit, bit } => {
                output.push_str(&format!("{prefix}measure q{qubit} -> c{bit}\n"));
            }
            KirOperation::Reset { qubit } => {
                output.push_str(&format!("{prefix}reset q{qubit}\n"));
            }
            KirOperation::If {
                condition,
                then_branch,
                else_branch,
            } => {
                output.push_str(&format!("{prefix}if c{condition}\n"));
                canonical_operations(then_branch, indent + 1, output);
                if !else_branch.is_empty() {
                    output.push_str(&format!("{prefix}else\n"));
                    canonical_operations(else_branch, indent + 1, output);
                }
                output.push_str(&format!("{prefix}end\n"));
            }
        }
    }
}
