use std::collections::BTreeSet;

use crate::ast::{Contract, Effect, Program, ResourceKey, Statement, StatementKind};
use crate::diagnostic::Diagnostic;
use crate::lexer::{lex, Token, TokenKind};

pub fn parse(source: &str) -> Result<Program, Diagnostic> {
    let tokens = lex(source)?;
    Parser { tokens, index: 0 }.program()
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    fn program(&mut self) -> Result<Program, Diagnostic> {
        self.keyword("operation")?;
        let name = self.ident()?;
        let mut effects = BTreeSet::new();
        let mut contracts = Vec::new();
        let mut logical_error_target = None;

        while !self.at(&TokenKind::LBrace) {
            let clause = self
                .peek_ident()
                .ok_or_else(|| self.expected("a clause or `{`"))?;
            match clause.as_str() {
                "effects" => {
                    self.bump();
                    self.expect(TokenKind::LParen, "`(`")?;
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
                }
                "requires" => {
                    self.bump();
                    self.expect(TokenKind::LParen, "`(`")?;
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
                }
                "target" => {
                    self.bump();
                    self.expect(TokenKind::LParen, "`(`")?;
                    self.keyword("logical_error")?;
                    self.expect(TokenKind::LessEqual, "`<=`")?;
                    logical_error_target = Some(self.number()?);
                    self.expect(TokenKind::RParen, "`)`")?;
                }
                _ => return Err(self.expected("`effects`, `requires`, `target`, or `{`")),
            }
        }

        let statements = self.block()?;
        self.expect(TokenKind::Eof, "end of file")?;
        Ok(Program {
            name,
            effects,
            contracts,
            logical_error_target,
            statements,
        })
    }

    fn block(&mut self) -> Result<Vec<Statement>, Diagnostic> {
        self.expect(TokenKind::LBrace, "`{`")?;
        let mut statements = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            if self.at(&TokenKind::Eof) {
                return Err(self.expected("`}`"));
            }
            statements.push(self.statement()?);
        }
        self.expect(TokenKind::RBrace, "`}`")?;
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Statement, Diagnostic> {
        let token = self.current().clone();
        let head = self
            .peek_ident()
            .ok_or_else(|| self.expected("a statement"))?;
        let kind = match head.as_str() {
            "let" => {
                self.bump();
                let target = self.ident()?;
                self.expect(TokenKind::Equal, "`=`")?;
                let operation = self.ident()?;
                match operation.as_str() {
                    "allocate" => {
                        self.empty_call()?;
                        StatementKind::Allocate {
                            name: target,
                            logical_model: None,
                        }
                    }
                    "allocate_logical" => {
                        self.expect(TokenKind::LParen, "`(`")?;
                        let model = self.ident()?;
                        self.expect(TokenKind::RParen, "`)`")?;
                        StatementKind::Allocate {
                            name: target,
                            logical_model: Some(model),
                        }
                    }
                    "measure" => {
                        self.expect(TokenKind::LParen, "`(`")?;
                        let qubit = self.ident()?;
                        self.expect(TokenKind::RParen, "`)`")?;
                        StatementKind::Measure {
                            result: target,
                            qubit,
                        }
                    }
                    source => StatementKind::Copy {
                        target,
                        source: source.to_string(),
                    },
                }
            }
            "if" => {
                self.bump();
                let condition = self.ident()?;
                let then_branch = self.block()?;
                let else_branch = if self.peek_ident().as_deref() == Some("else") {
                    self.bump();
                    self.block()?
                } else {
                    Vec::new()
                };
                return Ok(Statement {
                    kind: StatementKind::If {
                        condition,
                        then_branch,
                        else_branch,
                    },
                    line: token.line,
                    column: token.column,
                });
            }
            "reset" | "release" | "output" => {
                self.bump();
                self.expect(TokenKind::LParen, "`(`")?;
                let value = self.ident()?;
                self.expect(TokenKind::RParen, "`)`")?;
                match head.as_str() {
                    "reset" => StatementKind::Reset { qubit: value },
                    "release" => StatementKind::Release { qubit: value },
                    _ => StatementKind::Output { bit: value },
                }
            }
            "h" | "x" | "z" | "s" | "t" | "cx" | "cz" => {
                self.bump();
                self.expect(TokenKind::LParen, "`(`")?;
                let mut qubits = vec![self.ident()?];
                while self.consume(TokenKind::Comma) {
                    qubits.push(self.ident()?);
                }
                self.expect(TokenKind::RParen, "`)`")?;
                StatementKind::Gate { gate: head, qubits }
            }
            _ => {
                return Err(Diagnostic::new(
                    "P003",
                    format!("unknown statement `{head}`"),
                    token.line,
                    token.column,
                ))
            }
        };
        self.expect(TokenKind::Semicolon, "`;`")?;
        Ok(Statement {
            kind,
            line: token.line,
            column: token.column,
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
