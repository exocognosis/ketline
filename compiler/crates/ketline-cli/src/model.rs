use std::fs;
use std::path::Path;

use crate::diagnostic::Diagnostic;

#[derive(Debug, Clone)]
pub struct ResourceModel {
    pub name: String,
    pub physical_error_rate: f64,
    pub threshold: f64,
    pub prefactor: f64,
    pub physical_qubits_factor: f64,
    pub cycle_time_ns: f64,
}

#[derive(Debug, Clone)]
pub struct LogicalEstimate {
    pub code_distance: u64,
    pub physical_qubits: u64,
    pub logical_error_estimate: f64,
    pub estimated_cycles: u64,
    pub estimated_runtime_ns: f64,
}

impl ResourceModel {
    pub fn load(path: &Path) -> Result<Self, Diagnostic> {
        let text = fs::read_to_string(path).map_err(|error| {
            Diagnostic::new("M001", format!("cannot read model: {error}"), 1, 1)
        })?;
        let mut name = None;
        let mut physical_error_rate = None;
        let mut threshold = None;
        let mut prefactor = None;
        let mut physical_qubits_factor = None;
        let mut cycle_time_ns = None;
        for (index, raw_line) in text.lines().enumerate() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(Diagnostic::new(
                    "M001",
                    "model line must use `key = value`",
                    index + 1,
                    1,
                ));
            };
            let key = key.trim();
            let value = value.trim();
            let parse = || {
                value.parse::<f64>().map_err(|_| {
                    Diagnostic::new(
                        "M001",
                        format!("model value for `{key}` must be numeric"),
                        index + 1,
                        1,
                    )
                })
            };
            match key {
                "name" => name = Some(value.to_string()),
                "physical_error_rate" => physical_error_rate = Some(parse()?),
                "threshold" => threshold = Some(parse()?),
                "prefactor" => prefactor = Some(parse()?),
                "physical_qubits_factor" => physical_qubits_factor = Some(parse()?),
                "cycle_time_ns" => cycle_time_ns = Some(parse()?),
                _ => {
                    return Err(Diagnostic::new(
                        "M001",
                        format!("unknown model key `{key}`"),
                        index + 1,
                        1,
                    ))
                }
            }
        }
        let missing =
            |key: &'static str| Diagnostic::new("M001", format!("model is missing `{key}`"), 1, 1);
        Ok(Self {
            name: name.ok_or_else(|| missing("name"))?,
            physical_error_rate: physical_error_rate
                .ok_or_else(|| missing("physical_error_rate"))?,
            threshold: threshold.ok_or_else(|| missing("threshold"))?,
            prefactor: prefactor.ok_or_else(|| missing("prefactor"))?,
            physical_qubits_factor: physical_qubits_factor
                .ok_or_else(|| missing("physical_qubits_factor"))?,
            cycle_time_ns: cycle_time_ns.ok_or_else(|| missing("cycle_time_ns"))?,
        })
    }

    pub fn estimate(
        &self,
        logical_qubits: u64,
        logical_gates: u64,
        target: f64,
    ) -> Result<LogicalEstimate, Diagnostic> {
        if !(self.physical_error_rate > 0.0
            && self.threshold > 0.0
            && self.physical_error_rate < self.threshold
            && target > 0.0
            && target < 1.0)
        {
            return Err(Diagnostic::new(
                "M002",
                "model requires 0 < physical_error_rate < threshold and 0 < target < 1",
                1,
                1,
            ));
        }
        let ratio = self.physical_error_rate / self.threshold;
        for distance in (1..=99).step_by(2) {
            let logical_error = self.prefactor * ratio.powf((distance as f64 + 1.0) / 2.0);
            if logical_error <= target {
                let physical_qubits = (logical_qubits as f64
                    * self.physical_qubits_factor
                    * (distance * distance) as f64)
                    .ceil() as u64;
                let cycles = logical_gates.max(1) * distance;
                return Ok(LogicalEstimate {
                    code_distance: distance,
                    physical_qubits,
                    logical_error_estimate: logical_error,
                    estimated_cycles: cycles,
                    estimated_runtime_ns: cycles as f64 * self.cycle_time_ns,
                });
            }
        }
        Err(Diagnostic::new(
            "M003",
            "model cannot satisfy the target with code distance at most 99",
            1,
            1,
        ))
    }
}
