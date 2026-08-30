#!/usr/bin/env python3
"""Compare a QDK estimate with a published surface-code rule of thumb."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path

from estimate_qdk import ROOT, run_estimate


SOURCE = ROOT / "examples/03-logical-x.ket"
MODEL = ROOT / "models/qdk-gate-based-v1.json"
REFERENCE = {
    "title": "Surface codes: Towards practical large-scale quantum computation",
    "authors": "Fowler, Mariantoni, Martinis, and Cleland",
    "doi": "10.1103/PhysRevA.86.032324",
    "url": "https://arxiv.org/abs/1208.0928",
}


def analytic_baseline(
    physical_error_rate: float,
    logical_error_target: float,
    logical_steps: int = 2,
    cycle_time_ns: int = 1000,
) -> dict[str, object]:
    if not 0 < physical_error_rate < 0.01:
        raise ValueError("the rule of thumb requires an error rate below one percent")
    per_step_target = logical_error_target / logical_steps
    distance = 1
    while 0.1 * (100 * physical_error_rate) ** ((distance + 1) / 2) > per_step_target:
        distance += 2
    logical_error_per_step = 0.1 * (100 * physical_error_rate) ** ((distance + 1) / 2)
    return {
        "physical_error_rate": physical_error_rate,
        "logical_error_target": logical_error_target,
        "logical_steps": logical_steps,
        "code_distance": distance,
        "logical_error_per_step": logical_error_per_step,
        "physical_qubits_for_one_rotated_patch": 2 * distance * distance - 1,
        "lower_bound_runtime_ns": logical_steps * distance * cycle_time_ns,
        "cycle_time_ns": cycle_time_ns,
    }


def validate() -> dict[str, object]:
    qdk = run_estimate(SOURCE, MODEL)
    selected = min(qdk["estimates"], key=lambda item: (item["physical_qubits"], item["runtime_ns"]))
    model = json.loads(MODEL.read_text())
    target = float(qdk["estimator"]["effective_max_error"])
    baseline = analytic_baseline(float(model["architecture"]["error_rate"]), target)
    matrix = []
    for physical_error_rate in [0.001, 0.0001, 0.00001]:
        for logical_error_target in [1e-6, 1e-9, 1e-12]:
            matrix.append(analytic_baseline(physical_error_rate, logical_error_target))
    if not all(item["logical_error_per_step"] * item["logical_steps"] <= item["logical_error_target"] for item in matrix):
        raise AssertionError("an analytic baseline does not meet its error target")
    distances = [item["code_distance"] for item in matrix]
    if any(distance % 2 == 0 for distance in distances):
        raise AssertionError("surface-code distances must be odd")
    return {
        "schema": "ketline.estimate-baseline-validation.v1",
        "status": "passed",
        "source": qdk["source"],
        "qir": qdk["qir"],
        "qdk": {
            "model": qdk["model"],
            "estimator": qdk["estimator"],
            "selected_estimate": selected,
        },
        "independent_published_baseline": {
            "reference": REFERENCE,
            "formula": "p_L = 0.1 * (100 * p)^((d + 1) / 2)",
            "patch_qubits": "2 * d^2 - 1",
            "result": baseline,
        },
        "comparison": {
            "physical_qubit_ratio_qdk_to_single_patch": selected["physical_qubits"] / baseline["physical_qubits_for_one_rotated_patch"],
            "expected_difference": "QDK includes application tracing, fault-tolerant operations, and factory choices. The analytic baseline counts one rotated surface-code patch and is a lower bound.",
            "equivalence_claimed": False,
        },
        "sensitivity_dimensions": ["physical_error_rate", "logical_error_target", "code_distance", "cycle_time_ns"],
        "sensitivity_matrix": matrix,
        "limitations": [
            "The analytic rule is a published approximation, not a second full-stack estimator.",
            "The baseline omits routing, lattice surgery, magic-state factories, and decoder cost.",
            "Only the SurfaceCode and GateBased model families are validated in Ketline 1.1.",
        ],
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate()
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
