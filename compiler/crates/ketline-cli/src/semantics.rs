use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostic::Diagnostic;
use crate::kir::{KirOperation, KirProgram, SourceSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticResult {
    pub inferred_effects: BTreeSet<String>,
    pub qubits: BTreeMap<usize, QubitState>,
    pub defined_bits: BTreeSet<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QubitState {
    pub available: bool,
    pub known_zero: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Machine {
    effects: BTreeSet<String>,
    qubits: BTreeMap<usize, QubitState>,
    bits: BTreeSet<usize>,
}

/// Execute the KIR 1.1 ownership and effect transition model.
///
/// This model does not simulate quantum amplitudes. It defines the state changes
/// that the compiler uses for ownership, measurement, reset, release, output,
/// and structured branch joins.
pub fn execute(program: &KirProgram) -> Result<SemanticResult, Diagnostic> {
    crate::kir::validate(program)?;
    let mut machine = Machine::default();
    machine.operations(&program.operations)?;
    for (qubit, state) in &machine.qubits {
        if state.available {
            return Err(error(
                "S001",
                format!("qubit {qubit} has no terminal action"),
                SourceSpan { line: 1, column: 1 },
            ));
        }
    }
    let declared = program
        .declared_effects
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    for effect in &machine.effects {
        if !declared.contains(effect) {
            return Err(error(
                "S004",
                format!("operation does not declare the `{effect}` effect"),
                SourceSpan { line: 1, column: 1 },
            ));
        }
    }
    Ok(SemanticResult {
        inferred_effects: machine.effects,
        qubits: machine.qubits,
        defined_bits: machine.bits,
    })
}

impl Machine {
    fn operations(&mut self, operations: &[KirOperation]) -> Result<(), Diagnostic> {
        for operation in operations {
            match operation {
                KirOperation::Allocate { qubit, source, .. } => {
                    if self.qubits.contains_key(qubit) {
                        return Err(error(
                            "S001",
                            format!("qubit {qubit} is allocated more than once"),
                            *source,
                        ));
                    }
                    self.qubits.insert(
                        *qubit,
                        QubitState {
                            available: true,
                            known_zero: true,
                        },
                    );
                }
                KirOperation::Gate { qubits, source, .. } => {
                    for qubit in qubits {
                        let state = self.available(*qubit, *source)?;
                        state.known_zero = false;
                    }
                    self.effects.insert("unitary".to_string());
                }
                KirOperation::Measure { qubit, bit, source } => {
                    let state = self.available(*qubit, *source)?;
                    state.available = false;
                    self.bits.insert(*bit);
                    self.effects.insert("measure".to_string());
                }
                KirOperation::Reset { qubit, source } => {
                    let state = self.available(*qubit, *source)?;
                    state.known_zero = true;
                    self.effects.insert("reset".to_string());
                }
                KirOperation::Release { qubit, source } => {
                    let state = self.available(*qubit, *source)?;
                    if !state.known_zero {
                        return Err(error(
                            "S002",
                            format!("qubit {qubit} is not known to be zero at release"),
                            *source,
                        ));
                    }
                    state.available = false;
                }
                KirOperation::Output { bit, source, .. } => {
                    if !self.bits.contains(bit) {
                        return Err(error(
                            "S001",
                            format!("bit {bit} is not defined at output"),
                            *source,
                        ));
                    }
                    self.effects.insert("classical".to_string());
                }
                KirOperation::If {
                    condition,
                    then_branch,
                    else_branch,
                    source,
                    ..
                } => {
                    if !self.bits.contains(condition) {
                        return Err(error(
                            "S001",
                            format!("branch condition bit {condition} is not defined"),
                            *source,
                        ));
                    }
                    self.effects.insert("classical".to_string());
                    let mut then_machine = self.clone();
                    then_machine.operations(then_branch)?;
                    let mut else_machine = self.clone();
                    else_machine.operations(else_branch)?;
                    if then_machine.qubits.keys().ne(else_machine.qubits.keys())
                        || then_machine.bits != else_machine.bits
                        || then_machine.qubits.iter().any(|(qubit, left)| {
                            else_machine
                                .qubits
                                .get(qubit)
                                .is_none_or(|right| left.available != right.available)
                        })
                    {
                        return Err(error(
                            "S003",
                            "branches produce incompatible ownership states",
                            *source,
                        ));
                    }
                    self.qubits = then_machine
                        .qubits
                        .into_iter()
                        .map(|(qubit, left)| {
                            let right = else_machine.qubits[&qubit];
                            (
                                qubit,
                                QubitState {
                                    available: left.available,
                                    known_zero: left.known_zero && right.known_zero,
                                },
                            )
                        })
                        .collect();
                    self.bits = then_machine.bits;
                    self.effects = then_machine
                        .effects
                        .union(&else_machine.effects)
                        .cloned()
                        .collect();
                }
            }
        }
        Ok(())
    }

    fn available(
        &mut self,
        qubit: usize,
        source: SourceSpan,
    ) -> Result<&mut QubitState, Diagnostic> {
        let state = self.qubits.get_mut(&qubit).ok_or_else(|| {
            error(
                "S001",
                format!("qubit {qubit} is used before allocation"),
                source,
            )
        })?;
        if !state.available {
            return Err(error(
                "S001",
                format!("qubit {qubit} is no longer available"),
                source,
            ));
        }
        Ok(state)
    }
}

fn error(code: &'static str, message: impl Into<String>, source: SourceSpan) -> Diagnostic {
    Diagnostic::new(code, message, source.line, source.column)
}
