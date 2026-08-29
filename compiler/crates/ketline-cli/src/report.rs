use crate::analyze::Analysis;
use crate::ast::Program;

pub fn json(program: &Program, analysis: &Analysis) -> String {
    let gate_counts = analysis
        .resources
        .gate_counts
        .iter()
        .map(|(gate, count)| format!("\"{gate}\":{count}"))
        .collect::<Vec<_>>()
        .join(",");
    let effects = analysis
        .inferred_effects
        .iter()
        .map(|effect| format!("\"{}\"", effect.as_str()))
        .collect::<Vec<_>>()
        .join(",");
    let logical_error_target = program
        .logical_error_target
        .map_or_else(|| "null".to_string(), |value| value.to_string());
    format!(
        concat!(
            "{{",
            "\"schema\":\"ketline.resource-report.v3\",",
            "\"operation\":\"{}\",",
            "\"source_expansion\":{{",
            "\"operation_count\":{},",
            "\"expanded_call_count\":{},",
            "\"expanded_loop_iterations\":{},",
            "\"fixed_collection_count\":{}",
            "}},",
            "\"logical_error_target\":{},",
            "\"structural\":{{",
            "\"classification\":\"exact_except_depth_upper_bound\",",
            "\"physical_allocations\":{},",
            "\"logical_allocations\":{},",
            "\"max_concurrent_qubits\":{},",
            "\"gate_count\":{},",
            "\"logical_gate_count\":{},",
            "\"measurements\":{},",
            "\"resets\":{},",
            "\"branches\":{},",
            "\"depth_upper_bound\":{},",
            "\"gate_counts\":{{{}}},",
            "\"effects\":[{}]",
            "}}",
            "}}\n"
        ),
        program.name,
        program.operation_count,
        program.expanded_call_count,
        program.expanded_loop_iterations,
        program.fixed_collection_count,
        logical_error_target,
        analysis.resources.physical_allocations,
        analysis.resources.logical_allocations,
        analysis.resources.max_concurrent_qubits,
        analysis.resources.gate_count,
        analysis.resources.logical_gate_count,
        analysis.resources.measurements,
        analysis.resources.resets,
        analysis.resources.branches,
        analysis.resources.depth,
        gate_counts,
        effects
    )
}
