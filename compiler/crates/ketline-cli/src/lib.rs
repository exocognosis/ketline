pub mod analyze;
pub mod ast;
pub mod diagnostic;
pub mod emit;
pub mod evidence;
pub mod kir;
pub mod lexer;
pub mod parser;
pub mod profile;
pub mod qir;
pub mod report;
pub mod resource_policy;
pub mod semantics;
pub mod verifier;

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

pub fn build_qir(source: &str) -> Result<String, Vec<Diagnostic>> {
    let (program, _) = check_source(source)?;
    qir::emit(&program).map_err(|diagnostic| vec![diagnostic])
}

pub fn build_kir(source: &str) -> Result<String, Vec<Diagnostic>> {
    let (program, _) = check_source(source)?;
    let lowered = kir::lower_qir(&program).map_err(|diagnostic| vec![diagnostic])?;
    kir::serialize(&lowered).map_err(|diagnostic| vec![diagnostic])
}
