pub mod analyze;
pub mod ast;
pub mod diagnostic;
pub mod emit;
pub mod kir;
pub mod lexer;
pub mod model;
pub mod parser;
pub mod report;

use analyze::{analyze, Analysis};
use ast::Program;
use diagnostic::Diagnostic;

pub fn check_source(source: &str) -> Result<(Program, Analysis), Vec<Diagnostic>> {
    let program = parser::parse(source).map_err(|diagnostic| vec![diagnostic])?;
    let analysis = analyze(&program)?;
    Ok((program, analysis))
}

pub fn build_openqasm3(source: &str) -> Result<String, Vec<Diagnostic>> {
    let (program, _) = check_source(source)?;
    emit::openqasm3(&program).map_err(|diagnostic| vec![diagnostic])
}
