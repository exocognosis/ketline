use std::collections::BTreeSet;
use std::fmt::Write;

use crate::ast::Program;
use crate::diagnostic::Diagnostic;
use crate::kir::{self, KirOperation, KirProgram};

pub fn emit(program: &Program) -> Result<String, Diagnostic> {
    let kir = kir::lower_qir(program)?;
    Ok(emit_kir(&kir))
}

fn emit_kir(program: &KirProgram) -> String {
    let mut output = String::from("%Result = type opaque\n%Qubit = type opaque\n\n");
    let array_label = "0_a";
    writeln!(
        output,
        "@0 = internal constant [{} x i8] c\"{}\\00\"",
        array_label.len() + 1,
        array_label
    )
    .unwrap();
    for bit in 0..program.bit_count {
        let label = format!("{}_a{}r", bit + 1, bit);
        writeln!(
            output,
            "@{} = internal constant [{} x i8] c\"{}\\00\"",
            bit + 1,
            label.len() + 1,
            label
        )
        .unwrap();
    }
    output.push('\n');

    writeln!(output, "define i64 @ENTRYPOINT__{}() #0 {{", program.name).unwrap();
    output.push_str("block_0:\n");
    output.push_str("  call void @__quantum__rt__initialize(i8* null)\n");
    let mut body = BodyEmitter {
        next_block: 1,
        next_variable: 0,
    };
    body.operations(&program.operations, &mut output);
    if program.bit_count > 0 {
        writeln!(
            output,
            "  call void @__quantum__rt__array_record_output(i64 {}, i8* getelementptr inbounds ([{} x i8], [{} x i8]* @0, i64 0, i64 0))",
            program.bit_count,
            array_label.len() + 1,
            array_label.len() + 1
        )
        .unwrap();
        for bit in 0..program.bit_count {
            let label = format!("{}_a{}r", bit + 1, bit);
            writeln!(
                output,
                "  call void @__quantum__rt__result_record_output(%Result* inttoptr (i64 {bit} to %Result*), i8* getelementptr inbounds ([{} x i8], [{} x i8]* @{}, i64 0, i64 0))",
                label.len() + 1,
                label.len() + 1,
                bit + 1
            )
            .unwrap();
        }
    }
    output.push_str("  ret i64 0\n}\n\n");

    let features = Features::from_operations(&program.operations);
    output.push_str("declare void @__quantum__rt__initialize(i8*)\n\n");
    for gate in [
        "h", "x", "y", "z", "s", "sdg", "t", "tdg", "rx", "ry", "rz", "cx", "cy", "cz",
    ] {
        if features.gates.contains(gate) {
            if matches!(gate, "sdg" | "tdg") {
                let base = gate.trim_end_matches("dg");
                writeln!(
                    output,
                    "declare void @__quantum__qis__{base}__adj(%Qubit*)\n"
                )
                .unwrap();
            } else if matches!(gate, "rx" | "ry" | "rz") {
                writeln!(
                    output,
                    "declare void @__quantum__qis__{gate}__body(double, %Qubit*)\n"
                )
                .unwrap();
            } else if matches!(gate, "cx" | "cy" | "cz") {
                writeln!(
                    output,
                    "declare void @__quantum__qis__{gate}__body(%Qubit*, %Qubit*)\n"
                )
                .unwrap();
            } else {
                writeln!(
                    output,
                    "declare void @__quantum__qis__{gate}__body(%Qubit*)\n"
                )
                .unwrap();
            }
        }
    }
    if features.reset {
        output.push_str("declare void @__quantum__qis__reset__body(%Qubit*) #1\n\n");
    }
    if features.measure {
        output.push_str("declare void @__quantum__qis__m__body(%Qubit*, %Result*) #1\n\n");
    }
    if features.read_result {
        output.push_str("declare i1 @__quantum__rt__read_result(%Result*)\n\n");
    }
    if program.bit_count > 0 {
        output.push_str("declare void @__quantum__rt__array_record_output(i64, i8*)\n\n");
        output.push_str("declare void @__quantum__rt__result_record_output(%Result*, i8*)\n\n");
    }
    writeln!(
        output,
        "attributes #0 = {{ \"entry_point\" \"output_labeling_schema\" \"qir_profiles\"=\"adaptive_profile\" \"required_num_qubits\"=\"{}\" \"required_num_results\"=\"{}\" }}",
        program.qubit_count, program.bit_count
    )
    .unwrap();
    output.push_str("attributes #1 = { \"irreversible\" }\n\n");
    output.push_str("; module flags\n\n");
    output.push_str("!llvm.module.flags = !{!0, !1, !2, !3, !4, !5}\n\n");
    output.push_str("!0 = !{i32 1, !\"qir_major_version\", i32 1}\n");
    output.push_str("!1 = !{i32 7, !\"qir_minor_version\", i32 0}\n");
    output.push_str("!2 = !{i32 1, !\"dynamic_qubit_management\", i1 false}\n");
    output.push_str("!3 = !{i32 1, !\"dynamic_result_management\", i1 false}\n");
    output.push_str("!4 = !{i32 5, !\"int_computations\", !{!\"i64\"}}\n");
    output.push_str("!5 = !{i32 5, !\"float_computations\", !{!\"double\"}}\n");
    output
}

struct BodyEmitter {
    next_block: usize,
    next_variable: usize,
}

impl BodyEmitter {
    fn operations(&mut self, operations: &[KirOperation], output: &mut String) {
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
                    let mut arguments = parameters
                        .iter()
                        .map(|parameter| format!("double {parameter}"))
                        .collect::<Vec<_>>();
                    arguments.extend(
                        qubits
                            .iter()
                            .map(|qubit| format!("%Qubit* inttoptr (i64 {qubit} to %Qubit*)")),
                    );
                    let arguments = arguments.join(", ");
                    let (intrinsic, variant) = match gate.as_str() {
                        "sdg" => ("s", "adj"),
                        "tdg" => ("t", "adj"),
                        _ => (gate.as_str(), "body"),
                    };
                    writeln!(
                        output,
                        "  call void @__quantum__qis__{intrinsic}__{variant}({arguments})"
                    )
                    .unwrap();
                }
                KirOperation::Measure { qubit, bit, .. } => {
                    writeln!(
                        output,
                        "  call void @__quantum__qis__m__body(%Qubit* inttoptr (i64 {qubit} to %Qubit*), %Result* inttoptr (i64 {bit} to %Result*))"
                    )
                    .unwrap();
                }
                KirOperation::Reset { qubit, .. } => {
                    writeln!(
                        output,
                        "  call void @__quantum__qis__reset__body(%Qubit* inttoptr (i64 {qubit} to %Qubit*))"
                    )
                    .unwrap();
                }
                KirOperation::If {
                    condition,
                    expected,
                    then_branch,
                    else_branch,
                    ..
                } => self.if_operation(*condition, *expected, then_branch, else_branch, output),
            }
        }
    }

    fn if_operation(
        &mut self,
        condition: usize,
        expected: bool,
        then_branch: &[KirOperation],
        else_branch: &[KirOperation],
        output: &mut String,
    ) {
        let variable = self.next_variable;
        self.next_variable += 1;
        let then_block = self.allocate_block();
        let else_block = if else_branch.is_empty() {
            None
        } else {
            Some(self.allocate_block())
        };
        let continue_block = self.allocate_block();
        writeln!(
            output,
            "  %var_{variable} = call i1 @__quantum__rt__read_result(%Result* inttoptr (i64 {condition} to %Result*))"
        )
        .unwrap();
        let else_target = else_block.unwrap_or(continue_block);
        let (true_target, false_target) = if expected {
            (then_block, else_target)
        } else {
            (else_target, then_block)
        };
        writeln!(
            output,
            "  br i1 %var_{variable}, label %block_{true_target}, label %block_{false_target}"
        )
        .unwrap();
        writeln!(output, "block_{then_block}:").unwrap();
        self.operations(then_branch, output);
        writeln!(output, "  br label %block_{continue_block}").unwrap();
        if let Some(else_block) = else_block {
            writeln!(output, "block_{else_block}:").unwrap();
            self.operations(else_branch, output);
            writeln!(output, "  br label %block_{continue_block}").unwrap();
        }
        writeln!(output, "block_{continue_block}:").unwrap();
    }

    fn allocate_block(&mut self) -> usize {
        let block = self.next_block;
        self.next_block += 1;
        block
    }
}

#[derive(Default)]
struct Features {
    gates: BTreeSet<String>,
    measure: bool,
    reset: bool,
    read_result: bool,
}

impl Features {
    fn from_operations(operations: &[KirOperation]) -> Self {
        let mut features = Self::default();
        features.collect(operations);
        features
    }

    fn collect(&mut self, operations: &[KirOperation]) {
        for operation in operations {
            match operation {
                KirOperation::Gate { gate, .. } => {
                    self.gates.insert(gate.clone());
                }
                KirOperation::Measure { .. } => self.measure = true,
                KirOperation::Reset { .. } => self.reset = true,
                KirOperation::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    self.read_result = true;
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
