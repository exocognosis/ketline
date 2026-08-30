use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{Contract, Effect, Program, ResourceKey, Statement, StatementKind, ValueType};
use crate::diagnostic::Diagnostic;
use crate::lexer::{lex, Token, TokenKind};

const MAX_UNROLLED_ITERATIONS: u64 = 1024;

pub fn parse(source: &str) -> Result<Program, Diagnostic> {
    let tokens = lex(source)?;
    Parser {
        tokens,
        index: 0,
        collections: BTreeMap::new(),
        loop_indices: BTreeMap::new(),
        expanded_loop_iterations: 0,
        fixed_collection_count: 0,
        parameter_names: BTreeSet::new(),
    }
    .program()
}

#[derive(Debug, Clone)]
struct Parameter {
    name: String,
    value_type: ValueType,
}

#[derive(Debug, Clone)]
struct RawOperation {
    name: String,
    parameters: Vec<Parameter>,
    return_type: Option<ValueType>,
    effects: BTreeSet<Effect>,
    contracts: Vec<Contract>,
    logical_error_target: Option<f64>,
    statements: Vec<RawStatement>,
    loop_iterations: u64,
    fixed_collection_count: usize,
    entry: bool,
    line: usize,
    column: usize,
}

#[derive(Debug, Clone)]
struct RawStatement {
    kind: RawStatementKind,
    line: usize,
    column: usize,
}

#[derive(Debug, Clone)]
enum RawStatementKind {
    Core(StatementKind),
    If {
        condition: String,
        expected: bool,
        then_branch: Vec<RawStatement>,
        else_branch: Vec<RawStatement>,
    },
    Call {
        target: Option<String>,
        operation: String,
        arguments: Vec<String>,
    },
    Return {
        value: String,
    },
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    collections: BTreeMap<String, Vec<String>>,
    loop_indices: BTreeMap<String, usize>,
    expanded_loop_iterations: u64,
    fixed_collection_count: usize,
    parameter_names: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GateModifier {
    None,
    Controlled,
    Adjoint,
}

impl Parser {
    fn program(&mut self) -> Result<Program, Diagnostic> {
        let mut operations = BTreeMap::new();
        while !self.at(&TokenKind::Eof) {
            let operation = self.operation()?;
            if operations.contains_key(&operation.name) {
                return Err(Diagnostic::new(
                    "C001",
                    format!("operation `{}` is declared more than once", operation.name),
                    operation.line,
                    operation.column,
                ));
            }
            operations.insert(operation.name.clone(), operation);
        }
        if operations.is_empty() {
            return Err(self.expected("an operation"));
        }

        let explicit_entries = operations
            .values()
            .filter(|operation| operation.entry)
            .map(|operation| operation.name.clone())
            .collect::<Vec<_>>();
        let entry_name = match explicit_entries.as_slice() {
            [name] => name.clone(),
            [] if operations.len() == 1 => operations.keys().next().unwrap().clone(),
            [] => {
                return Err(Diagnostic::new(
                    "C005",
                    "a module with multiple operations requires one `entry operation`",
                    1,
                    1,
                ))
            }
            _ => {
                return Err(Diagnostic::new(
                    "C005",
                    "a module can contain only one entry operation",
                    1,
                    1,
                ))
            }
        };
        let entry = operations.get(&entry_name).unwrap();
        if !entry.parameters.is_empty() || entry.return_type.is_some() {
            return Err(Diagnostic::new(
                "C005",
                "the entry operation cannot have parameters or a return value",
                entry.line,
                entry.column,
            ));
        }

        validate_operations(&operations, &entry_name)?;
        let mut expander = Expander::new(&operations);
        let expanded = expander.expand(&entry_name, &[], "", (entry.line, entry.column))?;
        if expanded.returned.is_some() {
            return Err(Diagnostic::new(
                "C005",
                "the entry operation cannot return a value",
                entry.line,
                entry.column,
            ));
        }
        Ok(Program {
            name: entry.name.clone(),
            operation_count: operations.len(),
            expanded_call_count: expander.expanded_calls,
            expanded_loop_iterations: expander.expanded_loop_iterations,
            fixed_collection_count: expander.fixed_collection_count,
            effects: entry.effects.clone(),
            contracts: entry.contracts.clone(),
            logical_error_target: entry.logical_error_target,
            statements: expanded.statements,
        })
    }

    fn operation(&mut self) -> Result<RawOperation, Diagnostic> {
        let token = self.current().clone();
        let entry = if self.peek_ident().as_deref() == Some("entry") {
            self.bump();
            true
        } else {
            false
        };
        self.keyword("operation")?;
        let name = self.ident()?;
        let parameters = if self.consume(TokenKind::LParen) {
            let mut parameters = Vec::new();
            let mut parameter_names = BTreeSet::new();
            if !self.at(&TokenKind::RParen) {
                loop {
                    let parameter_token = self.current().clone();
                    let parameter_name = self.ident()?;
                    if !parameter_names.insert(parameter_name.clone()) {
                        return Err(Diagnostic::new(
                            "C007",
                            format!("parameter `{parameter_name}` is declared more than once"),
                            parameter_token.line,
                            parameter_token.column,
                        ));
                    }
                    self.expect(TokenKind::Colon, "`:`")?;
                    let value_type = self.value_type()?;
                    parameters.push(Parameter {
                        name: parameter_name,
                        value_type,
                    });
                    if !self.consume(TokenKind::Comma) {
                        break;
                    }
                }
            }
            self.expect(TokenKind::RParen, "`)`")?;
            parameters
        } else {
            Vec::new()
        };
        let return_type = if self.consume(TokenKind::Arrow) {
            Some(self.value_type()?)
        } else {
            None
        };

        let mut effects = BTreeSet::new();
        let mut contracts = Vec::new();
        let mut logical_error_target = None;
        while !self.at(&TokenKind::LBrace) {
            let clause = self
                .peek_ident()
                .ok_or_else(|| self.expected("a clause or `{`"))?;
            match clause.as_str() {
                "effects" => effects = self.effects_clause()?,
                "requires" => contracts = self.requires_clause()?,
                "target" => logical_error_target = Some(self.target_clause()?),
                _ => return Err(self.expected("`effects`, `requires`, `target`, or `{`")),
            }
        }

        self.collections.clear();
        self.loop_indices.clear();
        self.parameter_names = parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect();
        let loop_iterations_before = self.expanded_loop_iterations;
        let collections_before = self.fixed_collection_count;
        let statements = self.block()?;
        validate_return_shape(&statements, return_type, token.line, token.column)?;
        Ok(RawOperation {
            name,
            parameters,
            return_type,
            effects,
            contracts,
            logical_error_target,
            statements,
            loop_iterations: self.expanded_loop_iterations - loop_iterations_before,
            fixed_collection_count: self.fixed_collection_count - collections_before,
            entry,
            line: token.line,
            column: token.column,
        })
    }

    fn effects_clause(&mut self) -> Result<BTreeSet<Effect>, Diagnostic> {
        self.keyword("effects")?;
        self.expect(TokenKind::LParen, "`(`")?;
        let mut effects = BTreeSet::new();
        if !self.at(&TokenKind::RParen) {
            loop {
                let token = self.current().clone();
                let value = self.ident()?;
                let effect = Effect::parse(&value).ok_or_else(|| {
                    Diagnostic::new(
                        "P004",
                        format!("unknown effect `{value}`"),
                        token.line,
                        token.column,
                    )
                })?;
                effects.insert(effect);
                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(effects)
    }

    fn requires_clause(&mut self) -> Result<Vec<Contract>, Diagnostic> {
        self.keyword("requires")?;
        self.expect(TokenKind::LParen, "`(`")?;
        let mut contracts = Vec::new();
        if !self.at(&TokenKind::RParen) {
            loop {
                let token = self.current().clone();
                let value = self.ident()?;
                let key = ResourceKey::parse(&value).ok_or_else(|| {
                    Diagnostic::new(
                        "P005",
                        format!("unknown resource `{value}`"),
                        token.line,
                        token.column,
                    )
                })?;
                self.expect(TokenKind::LessEqual, "`<=`")?;
                let max = self.integer()?;
                contracts.push(Contract {
                    key,
                    max,
                    line: token.line,
                    column: token.column,
                });
                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(contracts)
    }

    fn target_clause(&mut self) -> Result<f64, Diagnostic> {
        self.keyword("target")?;
        self.expect(TokenKind::LParen, "`(`")?;
        self.keyword("logical_error")?;
        self.expect(TokenKind::LessEqual, "`<=`")?;
        let target = self.number()?;
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(target)
    }

    fn block(&mut self) -> Result<Vec<RawStatement>, Diagnostic> {
        self.expect(TokenKind::LBrace, "`{`")?;
        let mut statements = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            if self.at(&TokenKind::Eof) {
                return Err(self.expected("`}`"));
            }
            statements.extend(self.statement()?);
        }
        self.expect(TokenKind::RBrace, "`}`")?;
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Vec<RawStatement>, Diagnostic> {
        let token = self.current().clone();
        let head = self
            .peek_ident()
            .ok_or_else(|| self.expected("a statement"))?;
        match head.as_str() {
            "let" => self.let_statement(token),
            "if" => self.if_statement(token),
            "for" => self.for_statement(token),
            "return" => {
                self.bump();
                let value = self.value_ref()?;
                self.expect(TokenKind::Semicolon, "`;`")?;
                Ok(vec![RawStatement {
                    kind: RawStatementKind::Return { value },
                    line: token.line,
                    column: token.column,
                }])
            }
            "reset" | "release" | "output" => {
                self.bump();
                self.expect(TokenKind::LParen, "`(`")?;
                let value = self.value_ref()?;
                self.expect(TokenKind::RParen, "`)`")?;
                self.expect(TokenKind::Semicolon, "`;`")?;
                let kind = match head.as_str() {
                    "reset" => StatementKind::Reset { qubit: value },
                    "release" => StatementKind::Release { qubit: value },
                    _ => StatementKind::Output { bit: value },
                };
                Ok(vec![self.core(kind, &token)])
            }
            "controlled" => self.modified_gate_statement(token, GateModifier::Controlled),
            "adjoint" => self.modified_gate_statement(token, GateModifier::Adjoint),
            "h" | "x" | "y" | "z" | "s" | "sdg" | "t" | "tdg" | "cx" | "cy" | "cz" | "rx"
            | "ry" | "rz" => self.gate_statement(token, head, GateModifier::None),
            _ => {
                self.bump();
                let arguments = self.arguments()?;
                self.expect(TokenKind::Semicolon, "`;`")?;
                Ok(vec![RawStatement {
                    kind: RawStatementKind::Call {
                        target: None,
                        operation: head,
                        arguments,
                    },
                    line: token.line,
                    column: token.column,
                }])
            }
        }
    }

    fn modified_gate_statement(
        &mut self,
        token: Token,
        modifier: GateModifier,
    ) -> Result<Vec<RawStatement>, Diagnostic> {
        self.bump();
        let gate = self.ident()?;
        self.finish_gate_statement(token, gate, modifier)
    }

    fn gate_statement(
        &mut self,
        token: Token,
        gate: String,
        modifier: GateModifier,
    ) -> Result<Vec<RawStatement>, Diagnostic> {
        self.bump();
        self.finish_gate_statement(token, gate, modifier)
    }

    fn finish_gate_statement(
        &mut self,
        token: Token,
        gate: String,
        modifier: GateModifier,
    ) -> Result<Vec<RawStatement>, Diagnostic> {
        let rotation = matches!(gate.as_str(), "rx" | "ry" | "rz");
        let (mut parameters, qubits) = if rotation {
            self.expect(TokenKind::LParen, "`(`")?;
            let angle_token = self.current().clone();
            let angle = self.number()?;
            if !angle.is_finite() {
                return Err(Diagnostic::new(
                    "P007",
                    "a rotation angle must be finite",
                    angle_token.line,
                    angle_token.column,
                ));
            }
            self.expect(TokenKind::Comma, "`,`")?;
            let qubit = self.value_ref()?;
            self.expect(TokenKind::RParen, "`)`")?;
            (vec![canonical_number(angle)], vec![qubit])
        } else {
            (Vec::new(), self.arguments()?)
        };

        let gate = match modifier {
            GateModifier::None => gate,
            GateModifier::Controlled => match gate.as_str() {
                "x" => "cx".to_string(),
                "y" => "cy".to_string(),
                "z" => "cz".to_string(),
                _ => {
                    return Err(Diagnostic::new(
                        "P011",
                        format!("gate `{gate}` does not support the controlled modifier"),
                        token.line,
                        token.column,
                    ))
                }
            },
            GateModifier::Adjoint => match gate.as_str() {
                "s" => "sdg".to_string(),
                "sdg" => "s".to_string(),
                "t" => "tdg".to_string(),
                "tdg" => "t".to_string(),
                "rx" | "ry" | "rz" => {
                    let angle = parameters[0].parse::<f64>().expect("validated angle");
                    parameters[0] = canonical_number(-angle);
                    gate
                }
                "h" | "x" | "y" | "z" | "cx" | "cy" | "cz" => gate,
                _ => {
                    return Err(Diagnostic::new(
                        "P011",
                        format!("gate `{gate}` does not support the adjoint modifier"),
                        token.line,
                        token.column,
                    ))
                }
            },
        };
        self.expect(TokenKind::Semicolon, "`;`")?;
        Ok(vec![self.core(
            StatementKind::Gate {
                gate,
                parameters,
                qubits,
            },
            &token,
        )])
    }

    fn let_statement(&mut self, token: Token) -> Result<Vec<RawStatement>, Diagnostic> {
        self.bump();
        let target = self.ident()?;
        if self.parameter_names.contains(&target) {
            return Err(Diagnostic::new(
                "C007",
                format!("local value `{target}` shadows an operation parameter"),
                token.line,
                token.column,
            ));
        }
        self.expect(TokenKind::Equal, "`=`")?;
        let operation = self.ident()?;
        let statements = match operation.as_str() {
            "allocate" => {
                self.empty_call()?;
                vec![self.core(
                    StatementKind::Allocate {
                        name: target,
                        logical_model: None,
                    },
                    &token,
                )]
            }
            "allocate_logical" => {
                self.expect(TokenKind::LParen, "`(`")?;
                let model = self.ident()?;
                self.expect(TokenKind::RParen, "`)`")?;
                vec![self.core(
                    StatementKind::Allocate {
                        name: target,
                        logical_model: Some(model),
                    },
                    &token,
                )]
            }
            "allocate_array" => {
                self.expect(TokenKind::LParen, "`(`")?;
                let length = self.integer()?;
                self.expect(TokenKind::RParen, "`)`")?;
                if length == 0 || length > MAX_UNROLLED_ITERATIONS {
                    return Err(Diagnostic::new(
                        "P009",
                        format!("collection length must be in 1..={MAX_UNROLLED_ITERATIONS}"),
                        token.line,
                        token.column,
                    ));
                }
                let length = length as usize;
                let names = (0..length)
                    .map(|index| format!("{target}__{index}"))
                    .collect::<Vec<_>>();
                self.collections.insert(target, names.clone());
                self.fixed_collection_count += 1;
                names
                    .into_iter()
                    .map(|name| {
                        self.core(
                            StatementKind::Allocate {
                                name,
                                logical_model: None,
                            },
                            &token,
                        )
                    })
                    .collect()
            }
            "collect" => {
                let values = self.arguments()?;
                if values.is_empty() {
                    return Err(Diagnostic::new(
                        "P008",
                        "a fixed collection cannot be empty",
                        token.line,
                        token.column,
                    ));
                }
                self.collections.insert(target, values);
                self.fixed_collection_count += 1;
                Vec::new()
            }
            "measure" => {
                self.expect(TokenKind::LParen, "`(`")?;
                let qubit = self.value_ref()?;
                self.expect(TokenKind::RParen, "`)`")?;
                vec![self.core(
                    StatementKind::Measure {
                        result: target,
                        qubit,
                    },
                    &token,
                )]
            }
            source if self.at(&TokenKind::LBracket) => {
                let source = self.indexed_value(source, &token)?;
                vec![self.core(StatementKind::Copy { target, source }, &token)]
            }
            source if !self.at(&TokenKind::LParen) => vec![self.core(
                StatementKind::Copy {
                    target,
                    source: self.resolve_plain_value(source, &token)?,
                },
                &token,
            )],
            callee => {
                let arguments = self.arguments()?;
                vec![RawStatement {
                    kind: RawStatementKind::Call {
                        target: Some(target),
                        operation: callee.to_string(),
                        arguments,
                    },
                    line: token.line,
                    column: token.column,
                }]
            }
        };
        self.expect(TokenKind::Semicolon, "`;`")?;
        Ok(statements)
    }

    fn if_statement(&mut self, token: Token) -> Result<Vec<RawStatement>, Diagnostic> {
        self.bump();
        let negated = self.peek_ident().as_deref() == Some("not");
        if negated {
            self.bump();
        }
        let condition = self.value_ref()?;
        let mut expected = !negated;
        if self.consume(TokenKind::Equal) {
            self.expect(TokenKind::Equal, "`==`")?;
            let value_token = self.current().clone();
            let value = match &value_token.kind {
                TokenKind::Ident(value) => {
                    let value = value.clone();
                    self.bump();
                    value
                }
                _ => {
                    return Err(Diagnostic::new(
                        "P012",
                        "a Boolean comparison requires `true` or `false`",
                        value_token.line,
                        value_token.column,
                    ))
                }
            };
            expected = match value.as_str() {
                "true" => true,
                "false" => false,
                _ => {
                    return Err(Diagnostic::new(
                        "P012",
                        "a Boolean comparison requires `true` or `false`",
                        value_token.line,
                        value_token.column,
                    ))
                }
            };
            if negated {
                return Err(Diagnostic::new(
                    "P012",
                    "use either `not` or `==`, not both",
                    token.line,
                    token.column,
                ));
            }
        }
        let then_branch = self.block()?;
        let else_branch = if self.peek_ident().as_deref() == Some("else") {
            self.bump();
            self.block()?
        } else {
            Vec::new()
        };
        Ok(vec![RawStatement {
            kind: RawStatementKind::If {
                condition,
                expected,
                then_branch,
                else_branch,
            },
            line: token.line,
            column: token.column,
        }])
    }

    fn for_statement(&mut self, token: Token) -> Result<Vec<RawStatement>, Diagnostic> {
        self.bump();
        let variable = self.ident()?;
        self.keyword("in")?;
        let start = self.integer()?;
        self.expect(TokenKind::DotDot, "`..`")?;
        let end = self.integer()?;
        if end < start || end - start > MAX_UNROLLED_ITERATIONS {
            return Err(Diagnostic::new(
                "P009",
                format!("loop iteration count must be in 0..={MAX_UNROLLED_ITERATIONS}"),
                token.line,
                token.column,
            ));
        }
        self.expanded_loop_iterations += end - start;
        let body_start = self.index;
        let body_end = self.matching_brace(body_start)?;
        let previous = self.loop_indices.get(&variable).copied();
        let mut statements = Vec::new();
        if start == end {
            let saved_collections = self.collections.clone();
            self.loop_indices.insert(variable.clone(), start as usize);
            self.index = body_start;
            self.block()?;
            self.collections = saved_collections;
        }
        for value in start..end {
            self.loop_indices.insert(variable.clone(), value as usize);
            self.index = body_start;
            statements.extend(self.block()?);
            debug_assert_eq!(self.index, body_end + 1);
        }
        if let Some(value) = previous {
            self.loop_indices.insert(variable, value);
        } else {
            self.loop_indices.remove(&variable);
        }
        self.index = body_end + 1;
        Ok(statements)
    }

    fn matching_brace(&self, start: usize) -> Result<usize, Diagnostic> {
        if std::mem::discriminant(&self.tokens[start].kind)
            != std::mem::discriminant(&TokenKind::LBrace)
        {
            return Err(self.expected("`{`"));
        }
        let mut depth = 0usize;
        for (index, token) in self.tokens.iter().enumerate().skip(start) {
            match token.kind {
                TokenKind::LBrace => depth += 1,
                TokenKind::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(index);
                    }
                }
                _ => {}
            }
        }
        Err(self.expected("`}`"))
    }

    fn arguments(&mut self) -> Result<Vec<String>, Diagnostic> {
        self.expect(TokenKind::LParen, "`(`")?;
        let mut arguments = Vec::new();
        if !self.at(&TokenKind::RParen) {
            loop {
                arguments.push(self.value_ref()?);
                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(arguments)
    }

    fn value_ref(&mut self) -> Result<String, Diagnostic> {
        let token = self.current().clone();
        let base = self.ident()?;
        if self.consume(TokenKind::LBracket) {
            return self.indexed_value_body(&base, &token);
        }
        self.resolve_plain_value(&base, &token)
    }

    fn indexed_value(&mut self, base: &str, token: &Token) -> Result<String, Diagnostic> {
        self.expect(TokenKind::LBracket, "`[`")?;
        self.indexed_value_body(base, token)
    }

    fn indexed_value_body(&mut self, base: &str, token: &Token) -> Result<String, Diagnostic> {
        let index_token = self.current().clone();
        let index = match &index_token.kind {
            TokenKind::Number(_) => self.integer()? as usize,
            TokenKind::Ident(name) => {
                let name = name.clone();
                self.bump();
                self.loop_indices.get(&name).copied().ok_or_else(|| {
                    Diagnostic::new(
                        "P008",
                        format!("index `{name}` is not a bounded loop variable"),
                        index_token.line,
                        index_token.column,
                    )
                })?
            }
            _ => return Err(self.expected("a fixed collection index")),
        };
        self.expect(TokenKind::RBracket, "`]`")?;
        let values = self.collections.get(base).ok_or_else(|| {
            Diagnostic::new(
                "P008",
                format!("unknown fixed collection `{base}`"),
                token.line,
                token.column,
            )
        })?;
        values.get(index).cloned().ok_or_else(|| {
            Diagnostic::new(
                "P008",
                format!("collection index {index} is outside 0..{}", values.len()),
                index_token.line,
                index_token.column,
            )
        })
    }

    fn resolve_plain_value(&self, value: &str, token: &Token) -> Result<String, Diagnostic> {
        if self.collections.contains_key(value) {
            return Err(Diagnostic::new(
                "P008",
                format!("fixed collection `{value}` requires an index"),
                token.line,
                token.column,
            ));
        }
        Ok(value.to_string())
    }

    fn core(&self, kind: StatementKind, token: &Token) -> RawStatement {
        RawStatement {
            kind: RawStatementKind::Core(kind),
            line: token.line,
            column: token.column,
        }
    }

    fn value_type(&mut self) -> Result<ValueType, Diagnostic> {
        let token = self.current().clone();
        let name = self.ident()?;
        ValueType::parse(&name).ok_or_else(|| {
            Diagnostic::new(
                "P010",
                format!("unknown value type `{name}`"),
                token.line,
                token.column,
            )
        })
    }

    fn empty_call(&mut self) -> Result<(), Diagnostic> {
        self.expect(TokenKind::LParen, "`(`")?;
        self.expect(TokenKind::RParen, "`)`")
    }

    fn keyword(&mut self, expected: &str) -> Result<(), Diagnostic> {
        let token = self.current().clone();
        match &token.kind {
            TokenKind::Ident(value) if value == expected => {
                self.bump();
                Ok(())
            }
            _ => Err(Diagnostic::new(
                "P002",
                format!("expected `{expected}`"),
                token.line,
                token.column,
            )),
        }
    }

    fn ident(&mut self) -> Result<String, Diagnostic> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Ident(value) => {
                self.bump();
                Ok(value)
            }
            _ => Err(self.expected("an identifier")),
        }
    }

    fn integer(&mut self) -> Result<u64, Diagnostic> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Number(value) => {
                self.bump();
                value.parse().map_err(|_| {
                    Diagnostic::new(
                        "P006",
                        "expected a nonnegative integer",
                        token.line,
                        token.column,
                    )
                })
            }
            _ => Err(self.expected("a nonnegative integer")),
        }
    }

    fn number(&mut self) -> Result<f64, Diagnostic> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Number(value) => {
                self.bump();
                value.parse().map_err(|_| {
                    Diagnostic::new("P007", "expected a number", token.line, token.column)
                })
            }
            _ => Err(self.expected("a number")),
        }
    }

    fn peek_ident(&self) -> Option<String> {
        match &self.current().kind {
            TokenKind::Ident(value) => Some(value.clone()),
            _ => None,
        }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn bump(&mut self) {
        if self.index + 1 < self.tokens.len() {
            self.index += 1;
        }
    }

    fn at(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current().kind) == std::mem::discriminant(kind)
    }

    fn consume(&mut self, kind: TokenKind) -> bool {
        if self.at(&kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: TokenKind, description: &str) -> Result<(), Diagnostic> {
        if self.consume(kind) {
            Ok(())
        } else {
            Err(self.expected(description))
        }
    }

    fn expected(&self, expected: &str) -> Diagnostic {
        let token = self.current();
        Diagnostic::new(
            "P002",
            format!("expected {expected}"),
            token.line,
            token.column,
        )
    }
}

fn validate_return_shape(
    statements: &[RawStatement],
    return_type: Option<ValueType>,
    line: usize,
    column: usize,
) -> Result<(), Diagnostic> {
    let returns = statements
        .iter()
        .enumerate()
        .filter(|(_, statement)| matches!(statement.kind, RawStatementKind::Return { .. }))
        .collect::<Vec<_>>();
    for statement in statements {
        if let RawStatementKind::If {
            then_branch,
            else_branch,
            ..
        } = &statement.kind
        {
            if contains_return(then_branch) || contains_return(else_branch) {
                return Err(Diagnostic::new(
                    "C004",
                    "a return must be the final top-level statement",
                    statement.line,
                    statement.column,
                ));
            }
        }
    }
    match (return_type, returns.as_slice()) {
        (None, []) => Ok(()),
        (Some(_), [(index, _)]) if *index + 1 == statements.len() => Ok(()),
        (None, [(_, statement)]) => Err(Diagnostic::new(
            "C004",
            "an operation without a return type cannot return a value",
            statement.line,
            statement.column,
        )),
        (Some(_), []) => Err(Diagnostic::new(
            "C004",
            "an operation with a return type must return one value",
            line,
            column,
        )),
        _ => Err(Diagnostic::new(
            "C004",
            "an operation must have exactly one final return",
            line,
            column,
        )),
    }
}

fn contains_return(statements: &[RawStatement]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        RawStatementKind::Return { .. } => true,
        RawStatementKind::If {
            then_branch,
            else_branch,
            ..
        } => contains_return(then_branch) || contains_return(else_branch),
        _ => false,
    })
}

fn validate_operations(
    operations: &BTreeMap<String, RawOperation>,
    entry_name: &str,
) -> Result<(), Diagnostic> {
    for operation in operations.values() {
        validate_parameter_names(operation)?;
        if (!operation.contracts.is_empty() || operation.logical_error_target.is_some())
            && !operation.entry
            && operations.len() > 1
        {
            return Err(Diagnostic::new(
                "C006",
                "resource contracts are supported on the entry operation only",
                operation.line,
                operation.column,
            ));
        }
        let mut stack = Vec::new();
        validate_calls(operation, operations, &mut stack)?;
    }
    let mut reachable = BTreeSet::new();
    collect_reachable(entry_name, operations, &mut reachable);
    if let Some(operation) = operations
        .values()
        .find(|operation| !reachable.contains(&operation.name))
    {
        return Err(Diagnostic::new(
            "C008",
            format!(
                "operation `{}` is not reachable from the entry operation",
                operation.name
            ),
            operation.line,
            operation.column,
        ));
    }
    let mut memo = BTreeMap::new();
    for operation in operations.values().filter(|item| item.name != entry_name) {
        let inferred = infer_effects(&operation.name, operations, &mut memo)?;
        for effect in inferred {
            if !operation.effects.contains(&effect) {
                return Err(Diagnostic::new(
                    "E001",
                    format!(
                        "operation `{}` does not declare the `{}` effect",
                        operation.name,
                        effect.as_str()
                    ),
                    operation.line,
                    operation.column,
                ));
            }
        }
    }
    Ok(())
}

fn validate_parameter_names(operation: &RawOperation) -> Result<(), Diagnostic> {
    let parameters = operation
        .parameters
        .iter()
        .map(|parameter| parameter.name.as_str())
        .collect::<BTreeSet<_>>();
    for statement in walk_statements(&operation.statements) {
        let target = match &statement.kind {
            RawStatementKind::Core(StatementKind::Allocate { name, .. }) => Some(name),
            RawStatementKind::Core(StatementKind::Copy { target, .. }) => Some(target),
            RawStatementKind::Core(StatementKind::Measure { result, .. }) => Some(result),
            RawStatementKind::Call {
                target: Some(target),
                ..
            } => Some(target),
            _ => None,
        };
        if target.is_some_and(|name| parameters.contains(name.as_str())) {
            return Err(Diagnostic::new(
                "C007",
                format!(
                    "local value `{}` shadows an operation parameter",
                    target.unwrap()
                ),
                statement.line,
                statement.column,
            ));
        }
    }
    Ok(())
}

fn collect_reachable(
    name: &str,
    operations: &BTreeMap<String, RawOperation>,
    reachable: &mut BTreeSet<String>,
) {
    if !reachable.insert(name.to_string()) {
        return;
    }
    for statement in walk_statements(&operations[name].statements) {
        if let RawStatementKind::Call {
            operation: callee, ..
        } = &statement.kind
        {
            collect_reachable(callee, operations, reachable);
        }
    }
}

fn validate_calls(
    operation: &RawOperation,
    operations: &BTreeMap<String, RawOperation>,
    stack: &mut Vec<String>,
) -> Result<(), Diagnostic> {
    if stack.contains(&operation.name) {
        return Err(Diagnostic::new(
            "C002",
            format!("recursive call to `{}` is not allowed", operation.name),
            operation.line,
            operation.column,
        ));
    }
    stack.push(operation.name.clone());
    for statement in walk_statements(&operation.statements) {
        if let RawStatementKind::Call {
            target,
            operation: callee,
            arguments,
        } = &statement.kind
        {
            let called = operations.get(callee).ok_or_else(|| {
                Diagnostic::new(
                    "C001",
                    format!("unknown operation `{callee}`"),
                    statement.line,
                    statement.column,
                )
            })?;
            if called.parameters.len() != arguments.len() {
                return Err(Diagnostic::new(
                    "C003",
                    format!(
                        "operation `{callee}` requires {} argument(s)",
                        called.parameters.len()
                    ),
                    statement.line,
                    statement.column,
                ));
            }
            if target.is_some() != called.return_type.is_some() {
                return Err(Diagnostic::new(
                    "C004",
                    format!("call to `{callee}` does not match its return type"),
                    statement.line,
                    statement.column,
                ));
            }
            validate_calls(called, operations, stack)?;
        }
    }
    stack.pop();
    Ok(())
}

fn walk_statements(statements: &[RawStatement]) -> Vec<&RawStatement> {
    let mut result = Vec::new();
    for statement in statements {
        result.push(statement);
        if let RawStatementKind::If {
            then_branch,
            else_branch,
            ..
        } = &statement.kind
        {
            result.extend(walk_statements(then_branch));
            result.extend(walk_statements(else_branch));
        }
    }
    result
}

fn infer_effects(
    name: &str,
    operations: &BTreeMap<String, RawOperation>,
    memo: &mut BTreeMap<String, BTreeSet<Effect>>,
) -> Result<BTreeSet<Effect>, Diagnostic> {
    if let Some(effects) = memo.get(name) {
        return Ok(effects.clone());
    }
    let operation = &operations[name];
    let mut effects = BTreeSet::new();
    for statement in walk_statements(&operation.statements) {
        match &statement.kind {
            RawStatementKind::Core(StatementKind::Gate { .. }) => {
                effects.insert(Effect::Unitary);
            }
            RawStatementKind::Core(StatementKind::Measure { .. }) => {
                effects.insert(Effect::Measure);
            }
            RawStatementKind::Core(StatementKind::Reset { .. }) => {
                effects.insert(Effect::Reset);
            }
            RawStatementKind::Core(StatementKind::Output { .. }) | RawStatementKind::If { .. } => {
                effects.insert(Effect::Classical);
            }
            RawStatementKind::Call {
                operation: callee, ..
            } => effects.extend(infer_effects(callee, operations, memo)?),
            _ => {}
        }
    }
    memo.insert(name.to_string(), effects.clone());
    Ok(effects)
}

struct Expansion {
    statements: Vec<Statement>,
    returned: Option<(String, ValueType, usize, usize)>,
}

struct Expander<'a> {
    operations: &'a BTreeMap<String, RawOperation>,
    next_call: usize,
    expanded_calls: usize,
    expanded_loop_iterations: u64,
    fixed_collection_count: usize,
}

impl<'a> Expander<'a> {
    fn new(operations: &'a BTreeMap<String, RawOperation>) -> Self {
        Self {
            operations,
            next_call: 0,
            expanded_calls: 0,
            expanded_loop_iterations: 0,
            fixed_collection_count: 0,
        }
    }

    fn expand(
        &mut self,
        operation_name: &str,
        arguments: &[String],
        prefix: &str,
        call_source: (usize, usize),
    ) -> Result<Expansion, Diagnostic> {
        let operation = self.operations.get(operation_name).unwrap().clone();
        self.expanded_loop_iterations += operation.loop_iterations;
        self.fixed_collection_count += operation.fixed_collection_count;
        let mut names = operation
            .parameters
            .iter()
            .zip(arguments)
            .map(|(parameter, argument)| (parameter.name.clone(), argument.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut statements = Vec::new();
        for (parameter, argument) in operation.parameters.iter().zip(arguments) {
            statements.push(Statement {
                kind: StatementKind::AssertType {
                    value: argument.clone(),
                    expected: parameter.value_type,
                },
                line: call_source.0,
                column: call_source.1,
            });
        }
        let mut returned = None;
        self.expand_statements(
            &operation.statements,
            prefix,
            &mut names,
            &mut statements,
            &mut returned,
        )?;
        if let Some(expected) = operation.return_type {
            let Some((value, _, line, column)) = returned.as_ref() else {
                return Err(Diagnostic::new(
                    "C004",
                    format!("operation `{operation_name}` does not return a value"),
                    operation.line,
                    operation.column,
                ));
            };
            statements.push(Statement {
                kind: StatementKind::AssertType {
                    value: value.clone(),
                    expected,
                },
                line: *line,
                column: *column,
            });
            returned = Some((value.clone(), expected, *line, *column));
        }
        Ok(Expansion {
            statements,
            returned,
        })
    }

    fn expand_statements(
        &mut self,
        raw: &[RawStatement],
        prefix: &str,
        names: &mut BTreeMap<String, String>,
        output: &mut Vec<Statement>,
        returned: &mut Option<(String, ValueType, usize, usize)>,
    ) -> Result<(), Diagnostic> {
        for statement in raw {
            match &statement.kind {
                RawStatementKind::Core(kind) => {
                    let kind = self.rename_core(kind, prefix, names);
                    output.push(Statement {
                        kind,
                        line: statement.line,
                        column: statement.column,
                    });
                }
                RawStatementKind::If {
                    condition,
                    expected,
                    then_branch,
                    else_branch,
                } => {
                    let condition = resolve(names, condition);
                    let mut then_names = names.clone();
                    let mut then_output = Vec::new();
                    let mut then_return = None;
                    self.expand_statements(
                        then_branch,
                        prefix,
                        &mut then_names,
                        &mut then_output,
                        &mut then_return,
                    )?;
                    let mut else_names = names.clone();
                    let mut else_output = Vec::new();
                    let mut else_return = None;
                    self.expand_statements(
                        else_branch,
                        prefix,
                        &mut else_names,
                        &mut else_output,
                        &mut else_return,
                    )?;
                    for (name, value) in then_names.into_iter().chain(else_names) {
                        names.entry(name).or_insert(value);
                    }
                    output.push(Statement {
                        kind: StatementKind::If {
                            condition,
                            expected: *expected,
                            then_branch: then_output,
                            else_branch: else_output,
                        },
                        line: statement.line,
                        column: statement.column,
                    });
                }
                RawStatementKind::Call {
                    target,
                    operation,
                    arguments,
                } => {
                    let arguments = arguments
                        .iter()
                        .map(|argument| resolve(names, argument))
                        .collect::<Vec<_>>();
                    let call_prefix = format!("{prefix}__call{}_", self.next_call);
                    self.next_call += 1;
                    self.expanded_calls += 1;
                    let expansion = self.expand(
                        operation,
                        &arguments,
                        &call_prefix,
                        (statement.line, statement.column),
                    )?;
                    output.extend(expansion.statements);
                    if let Some(target) = target {
                        let canonical = declare(names, target, prefix);
                        let (source, value_type, _, _) = expansion.returned.unwrap();
                        let kind = match value_type {
                            ValueType::Qubit => StatementKind::Move {
                                target: canonical,
                                source,
                            },
                            ValueType::Bit => StatementKind::Copy {
                                target: canonical,
                                source,
                            },
                        };
                        output.push(Statement {
                            kind,
                            line: statement.line,
                            column: statement.column,
                        });
                    }
                }
                RawStatementKind::Return { value } => {
                    let value = resolve(names, value);
                    *returned = Some((value, ValueType::Bit, statement.line, statement.column));
                }
            }
        }
        Ok(())
    }

    fn rename_core(
        &self,
        kind: &StatementKind,
        prefix: &str,
        names: &mut BTreeMap<String, String>,
    ) -> StatementKind {
        match kind {
            StatementKind::Allocate {
                name,
                logical_model,
            } => StatementKind::Allocate {
                name: declare(names, name, prefix),
                logical_model: logical_model.clone(),
            },
            StatementKind::Copy { target, source } => StatementKind::Copy {
                target: declare(names, target, prefix),
                source: resolve(names, source),
            },
            StatementKind::Move { target, source } => StatementKind::Move {
                target: declare(names, target, prefix),
                source: resolve(names, source),
            },
            StatementKind::AssertType { value, expected } => StatementKind::AssertType {
                value: resolve(names, value),
                expected: *expected,
            },
            StatementKind::Gate {
                gate,
                parameters,
                qubits,
            } => StatementKind::Gate {
                gate: gate.clone(),
                parameters: parameters.clone(),
                qubits: qubits.iter().map(|value| resolve(names, value)).collect(),
            },
            StatementKind::Measure { result, qubit } => StatementKind::Measure {
                result: declare(names, result, prefix),
                qubit: resolve(names, qubit),
            },
            StatementKind::Reset { qubit } => StatementKind::Reset {
                qubit: resolve(names, qubit),
            },
            StatementKind::Release { qubit } => StatementKind::Release {
                qubit: resolve(names, qubit),
            },
            StatementKind::Output { bit } => StatementKind::Output {
                bit: resolve(names, bit),
            },
            StatementKind::If { .. } => unreachable!("raw if statements are expanded separately"),
        }
    }
}

fn declare(names: &mut BTreeMap<String, String>, name: &str, prefix: &str) -> String {
    let value = if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}{name}")
    };
    names.insert(name.to_string(), value.clone());
    value
}

fn canonical_number(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        value.to_string()
    }
}

fn resolve(names: &BTreeMap<String, String>, name: &str) -> String {
    names.get(name).cloned().unwrap_or_else(|| name.to_string())
}
