use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{Effect, Program, ResourceKey, Statement, StatementKind};
use crate::diagnostic::Diagnostic;

#[derive(Debug, Clone, Default)]
pub struct Resources {
    pub physical_allocations: u64,
    pub logical_allocations: u64,
    pub max_concurrent_qubits: u64,
    pub gate_count: u64,
    pub logical_gate_count: u64,
    pub measurements: u64,
    pub resets: u64,
    pub branches: u64,
    pub depth: u64,
    pub gate_counts: BTreeMap<String, u64>,
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub resources: Resources,
    pub inferred_effects: BTreeSet<Effect>,
    pub contract_decisions: Vec<ContractDecision>,
}

#[derive(Debug, Clone)]
pub struct ContractDecision {
    pub resource: String,
    pub actual: u64,
    pub limit: u64,
    pub passed: bool,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Qubit {
        available: bool,
        known_zero: bool,
        logical: bool,
        depth: u64,
    },
    Bit,
}

#[derive(Debug, Clone)]
struct Analyzer {
    values: BTreeMap<String, Value>,
    origins: BTreeMap<String, (usize, usize)>,
    resources: Resources,
    effects: BTreeSet<Effect>,
    effect_origins: BTreeMap<Effect, (usize, usize)>,
    diagnostics: Vec<Diagnostic>,
    current_qubits: u64,
}

pub fn analyze(program: &Program) -> Result<Analysis, Vec<Diagnostic>> {
    let mut analyzer = Analyzer {
        values: BTreeMap::new(),
        origins: BTreeMap::new(),
        resources: Resources::default(),
        effects: BTreeSet::new(),
        effect_origins: BTreeMap::new(),
        diagnostics: Vec::new(),
        current_qubits: 0,
    };
    analyzer.statements(&program.statements);

    for (name, value) in &analyzer.values {
        if matches!(
            value,
            Value::Qubit {
                available: true,
                ..
            }
        ) {
            let (line, column) = analyzer.origins.get(name).copied().unwrap_or((1, 1));
            analyzer.diagnostics.push(
                Diagnostic::new(
                    "Q004",
                    format!("qubit `{name}` leaves the operation without a terminal action"),
                    line,
                    column,
                )
                .with_help("measure the qubit, or reset and release it"),
            );
        }
    }

    for effect in &analyzer.effects {
        if !program.effects.contains(effect) {
            let (line, column) = analyzer
                .effect_origins
                .get(effect)
                .copied()
                .unwrap_or((1, 1));
            analyzer.diagnostics.push(
                Diagnostic::new(
                    "E001",
                    format!(
                        "operation does not declare the `{}` effect",
                        effect.as_str()
                    ),
                    line,
                    column,
                )
                .with_help(format!("add `{}` to the effects clause", effect.as_str())),
            );
        }
    }

    if analyzer.resources.logical_allocations > 0 && program.logical_error_target.is_none() {
        let (line, column) = analyzer
            .values
            .iter()
            .find_map(|(name, value)| match value {
                Value::Qubit { logical: true, .. } => analyzer.origins.get(name).copied(),
                _ => None,
            })
            .unwrap_or((1, 1));
        analyzer.diagnostics.push(
            Diagnostic::new(
                "R002",
                "logical qubits require a logical_error target",
                line,
                column,
            )
            .with_help("add `target(logical_error <= value)`"),
        );
    }

    let mut contract_decisions = Vec::new();
    for contract in &program.contracts {
        let actual = match contract.key {
            ResourceKey::Qubits | ResourceKey::TempQubits => {
                analyzer.resources.max_concurrent_qubits
            }
            ResourceKey::PhysicalQubits => analyzer.resources.physical_allocations,
            ResourceKey::LogicalQubits => analyzer.resources.logical_allocations,
            ResourceKey::Depth => analyzer.resources.depth,
            ResourceKey::Gates => analyzer.resources.gate_count,
            ResourceKey::Measurements => analyzer.resources.measurements,
            ResourceKey::Resets => analyzer.resources.resets,
            ResourceKey::Branches => analyzer.resources.branches,
            key => analyzer
                .resources
                .gate_counts
                .get(key.gate_name().expect("gate resource key"))
                .copied()
                .unwrap_or(0),
        };
        let passed = actual <= contract.max;
        contract_decisions.push(ContractDecision {
            resource: contract.key.as_str().to_string(),
            actual,
            limit: contract.max,
            passed,
            line: contract.line,
            column: contract.column,
        });
        if !passed {
            analyzer.diagnostics.push(
                Diagnostic::new(
                    "R001",
                    format!(
                        "resource `{}` is {actual}, which exceeds the contract limit {}",
                        contract.key.as_str(),
                        contract.max
                    ),
                    contract.line,
                    contract.column,
                )
                .with_help("increase the limit or reduce the program resource use"),
            );
        }
    }

    analyzer
        .diagnostics
        .sort_by_key(|diagnostic| (diagnostic.line, diagnostic.column, diagnostic.code));
    if analyzer.diagnostics.is_empty() {
        Ok(Analysis {
            resources: analyzer.resources,
            inferred_effects: analyzer.effects,
            contract_decisions,
        })
    } else {
        Err(analyzer.diagnostics)
    }
}

impl Analyzer {
    fn statements(&mut self, statements: &[Statement]) {
        for statement in statements {
            self.statement(statement);
        }
        self.resources.depth = self
            .values
            .values()
            .filter_map(|value| match value {
                Value::Qubit { depth, .. } => Some(*depth),
                Value::Bit => None,
            })
            .max()
            .unwrap_or(self.resources.depth)
            .max(self.resources.depth);
    }

    fn statement(&mut self, statement: &Statement) {
        match &statement.kind {
            StatementKind::Allocate {
                name,
                logical_model,
            } => {
                if self.values.contains_key(name) {
                    self.duplicate(name, statement);
                    return;
                }
                let logical = logical_model.is_some();
                self.values.insert(
                    name.clone(),
                    Value::Qubit {
                        available: true,
                        known_zero: true,
                        logical,
                        depth: 0,
                    },
                );
                self.origins
                    .insert(name.clone(), (statement.line, statement.column));
                if logical {
                    self.resources.logical_allocations += 1;
                } else {
                    self.resources.physical_allocations += 1;
                }
                self.current_qubits += 1;
                self.resources.max_concurrent_qubits = self
                    .resources
                    .max_concurrent_qubits
                    .max(self.current_qubits);
            }
            StatementKind::Copy { target, source } => {
                if self.values.contains_key(target) {
                    self.duplicate(target, statement);
                    return;
                }
                match self.values.get(source) {
                    Some(Value::Qubit { .. }) => self.diagnostics.push(
                        Diagnostic::new(
                            "Q001",
                            format!("qubit `{source}` cannot be copied into `{target}`"),
                            statement.line,
                            statement.column,
                        )
                        .with_help("move ownership through a supported operation instead"),
                    ),
                    Some(Value::Bit) => {
                        self.values.insert(target.clone(), Value::Bit);
                        self.origins
                            .insert(target.clone(), (statement.line, statement.column));
                    }
                    None => self.unknown(source, statement),
                }
            }
            StatementKind::Move { target, source } => {
                if self.values.contains_key(target) {
                    self.duplicate(target, statement);
                    return;
                }
                match self.values.get(source).cloned() {
                    Some(Value::Qubit {
                        available: true,
                        known_zero,
                        logical,
                        depth,
                    }) => {
                        if let Some(Value::Qubit { available, .. }) = self.values.get_mut(source) {
                            *available = false;
                        }
                        self.values.insert(
                            target.clone(),
                            Value::Qubit {
                                available: true,
                                known_zero,
                                logical,
                                depth,
                            },
                        );
                        self.origins
                            .insert(target.clone(), (statement.line, statement.column));
                    }
                    Some(Value::Qubit { .. }) => self.unavailable(source, statement),
                    Some(Value::Bit) => self.type_error(source, "qubit", statement),
                    None => self.unknown(source, statement),
                }
            }
            StatementKind::AssertType { value, expected } => match self.values.get(value) {
                Some(Value::Qubit { .. }) if *expected == crate::ast::ValueType::Qubit => {}
                Some(Value::Bit) if *expected == crate::ast::ValueType::Bit => {}
                Some(_) => self.type_error(value, expected.as_str(), statement),
                None => self.unknown(value, statement),
            },
            StatementKind::Gate {
                gate,
                parameters,
                qubits,
            } => {
                let expected = if matches!(gate.as_str(), "cx" | "cy" | "cz") {
                    2
                } else {
                    1
                };
                if qubits.len() != expected {
                    self.diagnostics.push(Diagnostic::new(
                        "T003",
                        format!("gate `{gate}` requires {expected} qubit argument(s)"),
                        statement.line,
                        statement.column,
                    ));
                    return;
                }
                let expected_parameters = if matches!(gate.as_str(), "rx" | "ry" | "rz") {
                    1
                } else {
                    0
                };
                if parameters.len() != expected_parameters {
                    self.diagnostics.push(Diagnostic::new(
                        "T003",
                        format!(
                            "gate `{gate}` requires {expected_parameters} numeric parameter(s)"
                        ),
                        statement.line,
                        statement.column,
                    ));
                    return;
                }
                let unique: BTreeSet<_> = qubits.iter().collect();
                if unique.len() != qubits.len() {
                    self.diagnostics.push(Diagnostic::new(
                        "Q003",
                        "one gate cannot borrow the same qubit more than once",
                        statement.line,
                        statement.column,
                    ));
                    return;
                }
                let mut max_depth = 0;
                let mut valid = true;
                let mut logical_gate = false;
                for name in qubits {
                    match self.values.get(name) {
                        Some(Value::Qubit {
                            available: true,
                            logical,
                            depth,
                            ..
                        }) => {
                            max_depth = max_depth.max(*depth);
                            logical_gate |= *logical;
                        }
                        Some(Value::Qubit { .. }) => {
                            self.unavailable(name, statement);
                            valid = false;
                        }
                        Some(Value::Bit) => {
                            self.type_error(name, "qubit", statement);
                            valid = false;
                        }
                        None => {
                            self.unknown(name, statement);
                            valid = false;
                        }
                    }
                }
                if !valid {
                    return;
                }
                let next_depth = max_depth + 1;
                for name in qubits {
                    if let Some(Value::Qubit {
                        known_zero, depth, ..
                    }) = self.values.get_mut(name)
                    {
                        *known_zero = false;
                        *depth = next_depth;
                    }
                }
                self.add_effect(Effect::Unitary, statement);
                self.resources.gate_count += 1;
                *self.resources.gate_counts.entry(gate.clone()).or_default() += 1;
                if logical_gate {
                    self.resources.logical_gate_count += 1;
                }
                self.resources.depth = self.resources.depth.max(next_depth);
            }
            StatementKind::Measure { result, qubit } => {
                if self.values.contains_key(result) {
                    self.duplicate(result, statement);
                    return;
                }
                let depth = match self.values.get(qubit) {
                    Some(Value::Qubit {
                        available: true,
                        depth,
                        ..
                    }) => *depth,
                    Some(Value::Qubit { .. }) => {
                        self.unavailable(qubit, statement);
                        return;
                    }
                    Some(Value::Bit) => {
                        self.type_error(qubit, "qubit", statement);
                        return;
                    }
                    None => {
                        self.unknown(qubit, statement);
                        return;
                    }
                };
                if let Some(Value::Qubit { available, .. }) = self.values.get_mut(qubit) {
                    *available = false;
                }
                self.values.insert(result.clone(), Value::Bit);
                self.origins
                    .insert(result.clone(), (statement.line, statement.column));
                self.current_qubits = self.current_qubits.saturating_sub(1);
                self.add_effect(Effect::Measure, statement);
                self.resources.measurements += 1;
                self.resources.depth = self.resources.depth.max(depth + 1);
            }
            StatementKind::Reset { qubit } => {
                let depth = match self.values.get(qubit) {
                    Some(Value::Qubit {
                        available: true,
                        depth,
                        ..
                    }) => *depth,
                    Some(Value::Qubit { .. }) => {
                        self.unavailable(qubit, statement);
                        return;
                    }
                    Some(Value::Bit) => {
                        self.type_error(qubit, "qubit", statement);
                        return;
                    }
                    None => {
                        self.unknown(qubit, statement);
                        return;
                    }
                };
                if let Some(Value::Qubit {
                    known_zero,
                    depth: value_depth,
                    ..
                }) = self.values.get_mut(qubit)
                {
                    *known_zero = true;
                    *value_depth = depth + 1;
                }
                self.add_effect(Effect::Reset, statement);
                self.resources.resets += 1;
                self.resources.depth = self.resources.depth.max(depth + 1);
            }
            StatementKind::Release { qubit } => match self.values.get(qubit) {
                Some(Value::Qubit {
                    available: true,
                    known_zero: true,
                    ..
                }) => {
                    if let Some(Value::Qubit { available, .. }) = self.values.get_mut(qubit) {
                        *available = false;
                    }
                    self.current_qubits = self.current_qubits.saturating_sub(1);
                }
                Some(Value::Qubit {
                    available: true,
                    known_zero: false,
                    ..
                }) => self.diagnostics.push(
                    Diagnostic::new(
                        "Q005",
                        format!("qubit `{qubit}` is not known to be zero at release"),
                        statement.line,
                        statement.column,
                    )
                    .with_help("reset the qubit before release, or measure it"),
                ),
                Some(Value::Qubit { .. }) => self.unavailable(qubit, statement),
                Some(Value::Bit) => self.type_error(qubit, "qubit", statement),
                None => self.unknown(qubit, statement),
            },
            StatementKind::Output { bit } => {
                match self.values.get(bit) {
                    Some(Value::Bit) => {}
                    Some(Value::Qubit { .. }) => self.type_error(bit, "bit", statement),
                    None => self.unknown(bit, statement),
                }
                self.add_effect(Effect::Classical, statement);
            }
            StatementKind::If {
                condition,
                expected: _,
                then_branch,
                else_branch,
            } => {
                self.resources.branches += 1;
                match self.values.get(condition) {
                    Some(Value::Bit) => {}
                    Some(Value::Qubit { .. }) => {
                        self.type_error(condition, "bit", statement);
                        return;
                    }
                    None => {
                        self.unknown(condition, statement);
                        return;
                    }
                }
                self.add_effect(Effect::Classical, statement);
                let base = self.clone();
                let mut then_analyzer = base.clone();
                then_analyzer.statements(then_branch);
                let mut else_analyzer = base.clone();
                else_analyzer.statements(else_branch);

                self.merge_branches(statement, &base, then_analyzer, else_analyzer);
            }
        }
    }

    fn merge_branches(
        &mut self,
        statement: &Statement,
        base: &Analyzer,
        then_analyzer: Analyzer,
        else_analyzer: Analyzer,
    ) {
        self.diagnostics = base.diagnostics.clone();
        self.diagnostics.extend(then_analyzer.diagnostics.clone());
        self.diagnostics.extend(else_analyzer.diagnostics.clone());

        let names: BTreeSet<_> = then_analyzer
            .values
            .keys()
            .chain(else_analyzer.values.keys())
            .cloned()
            .collect();
        let mut merged = BTreeMap::new();
        for name in names {
            match (
                then_analyzer.values.get(&name),
                else_analyzer.values.get(&name),
            ) {
                (
                    Some(Value::Qubit {
                        available: a_available,
                        known_zero: a_zero,
                        logical: a_logical,
                        depth: a_depth,
                    }),
                    Some(Value::Qubit {
                        available: b_available,
                        known_zero: b_zero,
                        logical: b_logical,
                        depth: b_depth,
                    }),
                ) if a_available == b_available && a_logical == b_logical => {
                    merged.insert(
                        name,
                        Value::Qubit {
                            available: *a_available,
                            known_zero: *a_zero && *b_zero,
                            logical: *a_logical,
                            depth: (*a_depth).max(*b_depth),
                        },
                    );
                }
                (Some(Value::Bit), Some(Value::Bit)) => {
                    merged.insert(name, Value::Bit);
                }
                (left, right) if left == right => {
                    if let Some(value) = left {
                        merged.insert(name, value.clone());
                    }
                }
                _ => self.diagnostics.push(
                    Diagnostic::new(
                        "Q006",
                        format!("branches leave `{name}` in incompatible ownership states"),
                        statement.line,
                        statement.column,
                    )
                    .with_help("consume, preserve, or create the value in both branches"),
                ),
            }
        }
        self.values = merged;
        self.origins = then_analyzer.origins.clone();
        for (name, origin) in &else_analyzer.origins {
            self.origins.entry(name.clone()).or_insert(*origin);
        }
        self.effects = then_analyzer
            .effects
            .union(&else_analyzer.effects)
            .copied()
            .collect();
        self.effects.insert(Effect::Classical);
        self.effect_origins = then_analyzer.effect_origins.clone();
        for (effect, origin) in &else_analyzer.effect_origins {
            self.effect_origins.entry(*effect).or_insert(*origin);
        }
        self.effect_origins
            .entry(Effect::Classical)
            .or_insert((statement.line, statement.column));

        self.resources.physical_allocations = base.resources.physical_allocations
            + (then_analyzer.resources.physical_allocations - base.resources.physical_allocations)
            + (else_analyzer.resources.physical_allocations - base.resources.physical_allocations);
        self.resources.logical_allocations = base.resources.logical_allocations
            + (then_analyzer.resources.logical_allocations - base.resources.logical_allocations)
            + (else_analyzer.resources.logical_allocations - base.resources.logical_allocations);
        self.resources.gate_count = base.resources.gate_count
            + (then_analyzer.resources.gate_count - base.resources.gate_count)
            + (else_analyzer.resources.gate_count - base.resources.gate_count);
        self.resources.logical_gate_count = base.resources.logical_gate_count
            + (then_analyzer.resources.logical_gate_count - base.resources.logical_gate_count)
            + (else_analyzer.resources.logical_gate_count - base.resources.logical_gate_count);
        self.resources.measurements = base.resources.measurements
            + (then_analyzer.resources.measurements - base.resources.measurements)
            + (else_analyzer.resources.measurements - base.resources.measurements);
        self.resources.resets = base.resources.resets
            + (then_analyzer.resources.resets - base.resources.resets)
            + (else_analyzer.resources.resets - base.resources.resets);
        self.resources.branches = base.resources.branches
            + (then_analyzer.resources.branches - base.resources.branches)
            + (else_analyzer.resources.branches - base.resources.branches);
        self.resources.max_concurrent_qubits = then_analyzer
            .resources
            .max_concurrent_qubits
            .max(else_analyzer.resources.max_concurrent_qubits);
        self.resources.depth = then_analyzer
            .resources
            .depth
            .max(else_analyzer.resources.depth);
        self.resources.gate_counts = base.resources.gate_counts.clone();
        for (gate, count) in &then_analyzer.resources.gate_counts {
            let base_count = base.resources.gate_counts.get(gate).copied().unwrap_or(0);
            *self.resources.gate_counts.entry(gate.clone()).or_default() += count - base_count;
        }
        for (gate, count) in &else_analyzer.resources.gate_counts {
            let base_count = base.resources.gate_counts.get(gate).copied().unwrap_or(0);
            *self.resources.gate_counts.entry(gate.clone()).or_default() += count - base_count;
        }
        self.current_qubits = then_analyzer
            .current_qubits
            .max(else_analyzer.current_qubits);
    }

    fn duplicate(&mut self, name: &str, statement: &Statement) {
        self.diagnostics.push(Diagnostic::new(
            "T001",
            format!("value `{name}` is already declared"),
            statement.line,
            statement.column,
        ));
    }

    fn unknown(&mut self, name: &str, statement: &Statement) {
        self.diagnostics.push(Diagnostic::new(
            "T002",
            format!("unknown value `{name}`"),
            statement.line,
            statement.column,
        ));
    }

    fn unavailable(&mut self, name: &str, statement: &Statement) {
        self.diagnostics.push(
            Diagnostic::new(
                "Q002",
                format!("qubit `{name}` is no longer available"),
                statement.line,
                statement.column,
            )
            .with_help("do not use a qubit after measurement or release"),
        );
    }

    fn type_error(&mut self, name: &str, expected: &str, statement: &Statement) {
        self.diagnostics.push(Diagnostic::new(
            "T002",
            format!("value `{name}` is not a {expected}"),
            statement.line,
            statement.column,
        ));
    }

    fn add_effect(&mut self, effect: Effect, statement: &Statement) {
        self.effects.insert(effect);
        self.effect_origins
            .entry(effect)
            .or_insert((statement.line, statement.column));
    }
}
