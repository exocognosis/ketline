use crate::analyze::Analysis;
use crate::ast::Program;
use crate::model::{LogicalEstimate, ResourceModel};

pub fn json(
    program: &Program,
    analysis: &Analysis,
    model: Option<(&ResourceModel, &LogicalEstimate)>,
) -> String {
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
    let model_json = match model {
        Some((model, estimate)) => format!(
            concat!(
                ",\"logical_estimate\":{{",
                "\"classification\":\"estimated\",",
                "\"model\":\"{}\",",
                "\"physical_error_rate\":{},",
                "\"threshold\":{},",
                "\"prefactor\":{},",
                "\"physical_qubits_factor\":{},",
                "\"cycle_time_ns\":{},",
                "\"logical_error_formula\":\"prefactor*(physical_error_rate/threshold)^((distance+1)/2)\",",
                "\"physical_qubits_formula\":\"ceil(logical_qubits*physical_qubits_factor*distance^2)\",",
                "\"runtime_formula\":\"max(logical_gates,1)*distance*cycle_time_ns\",",
                "\"code_distance\":{},",
                "\"physical_qubits\":{},",
                "\"logical_error_estimate\":{},",
                "\"estimated_cycles\":{},",
                "\"estimated_runtime_ns\":{}",
                "}}"
            ),
            model.name,
            model.physical_error_rate,
            model.threshold,
            model.prefactor,
            model.physical_qubits_factor,
            model.cycle_time_ns,
            estimate.code_distance,
            estimate.physical_qubits,
            estimate.logical_error_estimate,
            estimate.estimated_cycles,
            estimate.estimated_runtime_ns
        ),
        None => String::new(),
    };
    format!(
        concat!(
            "{{",
            "\"schema\":\"ketline.resource-report.v0\",",
            "\"operation\":\"{}\",",
            "\"structural\":{{",
            "\"classification\":\"exact_except_depth_upper_bound\",",
            "\"physical_allocations\":{},",
            "\"logical_allocations\":{},",
            "\"max_concurrent_qubits\":{},",
            "\"gate_count\":{},",
            "\"logical_gate_count\":{},",
            "\"measurements\":{},",
            "\"resets\":{},",
            "\"depth_upper_bound\":{},",
            "\"gate_counts\":{{{}}},",
            "\"effects\":[{}]",
            "}}{}",
            "}}\n"
        ),
        program.name,
        analysis.resources.physical_allocations,
        analysis.resources.logical_allocations,
        analysis.resources.max_concurrent_qubits,
        analysis.resources.gate_count,
        analysis.resources.logical_gate_count,
        analysis.resources.measurements,
        analysis.resources.resets,
        analysis.resources.depth,
        gate_counts,
        effects,
        model_json
    )
}
