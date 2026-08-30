use crate::ast::Program;
use crate::diagnostic::Diagnostic;
use crate::kir::{self, KirOperation, KirProgram};

pub fn openqasm3(program: &Program) -> Result<String, Diagnostic> {
    let kir = kir::lower_physical(program)?;
    let mut body = String::new();
    statements(&kir.operations, 0, &mut body);

    let mut output = String::from("OPENQASM 3.0;\ninclude \"stdgates.inc\";\n");
    if kir.qubit_count > 0 {
        output.push_str(&format!("qubit[{}] q;\n", kir.qubit_count));
    }
    if kir.bit_count > 0 {
        output.push_str(&format!("bit[{}] c;\n", kir.bit_count));
    }
    if !kir.outputs.is_empty() {
        output.push_str(&format!("// ketline outputs: {}\n", output_names(&kir)));
    }
    output.push_str(&body);
    Ok(output)
}

fn output_names(program: &KirProgram) -> String {
    program
        .outputs
        .iter()
        .map(|item| format!("{}=c[{}]", item.name, item.bit))
        .collect::<Vec<_>>()
        .join(", ")
}

fn statements(operations: &[KirOperation], indent: usize, output: &mut String) {
    let prefix = "    ".repeat(indent);
    for operation in operations {
        match operation {
            KirOperation::Allocate { .. }
            | KirOperation::Release { .. }
            | KirOperation::Output { .. } => {}
            KirOperation::Gate {
                gate,
                parameters,
                qubits,
                ..
            } => {
                let args = qubits
                    .iter()
                    .map(|qubit| format!("q[{qubit}]"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let parameters = if parameters.is_empty() {
                    String::new()
                } else {
                    format!("({})", parameters.join(", "))
                };
                output.push_str(&format!("{prefix}{gate}{parameters} {args};\n"));
            }
            KirOperation::Measure { qubit, bit, .. } => {
                output.push_str(&format!("{prefix}c[{bit}] = measure q[{qubit}];\n"));
            }
            KirOperation::Reset { qubit, .. } => {
                output.push_str(&format!("{prefix}reset q[{qubit}];\n"));
            }
            KirOperation::If {
                condition,
                expected,
                then_branch,
                else_branch,
                ..
            } => {
                output.push_str(&format!("{prefix}if (c[{condition}] == {expected}) {{\n"));
                statements(then_branch, indent + 1, output);
                output.push_str(&format!("{prefix}}}"));
                if else_branch.is_empty() {
                    output.push('\n');
                } else {
                    output.push_str(" else {\n");
                    statements(else_branch, indent + 1, output);
                    output.push_str(&format!("{prefix}}}\n"));
                }
            }
        }
    }
}
