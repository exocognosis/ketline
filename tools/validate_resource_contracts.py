#!/usr/bin/env python3
"""Validate every Ketline 1.0 structural resource-contract boundary."""

from __future__ import annotations

import argparse
import json
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler/Cargo.toml"


CASES: dict[str, tuple[int, str, str]] = {
    "qubits": (1, "", "    let q = allocate();\n    release(q);"),
    "physical_qubits": (1, "", "    let q = allocate();\n    release(q);"),
    "logical_qubits": (
        1,
        "target(logical_error <= 1e-6)",
        "    let q = allocate_logical(surface_code);\n    release(q);",
    ),
    "temp_qubits": (1, "", "    let q = allocate();\n    release(q);"),
    "depth": (
        2,
        "effects(unitary, reset)",
        "    let q = allocate();\n    x(q);\n    reset(q);\n    release(q);",
    ),
    "gates": (
        1,
        "effects(unitary, reset)",
        "    let q = allocate();\n    x(q);\n    reset(q);\n    release(q);",
    ),
    "measurements": (
        1,
        "effects(measure)",
        "    let q = allocate();\n    let bit = measure(q);",
    ),
    "resets": (
        1,
        "effects(reset)",
        "    let q = allocate();\n    reset(q);\n    release(q);",
    ),
    "branches": (
        1,
        "effects(unitary, measure, reset, classical)",
        "    let selector = allocate();\n    let target = allocate();\n    let bit = measure(selector);\n    if bit {\n        x(target);\n    } else {\n        z(target);\n    }\n    reset(target);\n    release(target);",
    ),
}

for gate in ["h", "x", "z", "s", "t"]:
    CASES[f"{gate}_gates"] = (
        1,
        "effects(unitary, reset)",
        f"    let q = allocate();\n    {gate}(q);\n    reset(q);\n    release(q);",
    )
for gate in ["cx", "cz"]:
    CASES[f"{gate}_gates"] = (
        1,
        "effects(unitary, reset)",
        f"    let a = allocate();\n    let b = allocate();\n    {gate}(a, b);\n    reset(a);\n    reset(b);\n    release(a);\n    release(b);",
    )


def ketline(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            str(MANIFEST),
            "-p",
            "ketline-cli",
            "--",
            *args,
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )


def source(resource: str, limit: int, clauses: str, body: str) -> str:
    return f"entry operation contract_{resource}\n{clauses}\nrequires({resource} <= {limit})\n{{\n{body}\n}}\n"


def validate() -> dict[str, object]:
    results = []
    with tempfile.TemporaryDirectory(prefix="ketline-contracts-") as directory_name:
        directory = Path(directory_name)
        for resource, (actual, clauses, body) in sorted(CASES.items()):
            boundaries = []
            for relation, limit, should_pass in [
                ("below_limit", actual + 1, True),
                ("at_limit", actual, True),
                ("above_limit", actual - 1, False),
            ]:
                path = directory / f"{resource}-{relation}.ket"
                path.write_text(source(resource, limit, clauses, body))
                command = ("resources", str(path)) if should_pass else ("check", str(path))
                result = ketline(*command)
                if should_pass:
                    if result.returncode != 0:
                        raise AssertionError(f"{resource} {relation} failed: {result.stderr}")
                    report = json.loads(result.stdout)
                    decision = report["structural"]
                    if resource.endswith("_gates"):
                        observed = decision["gate_counts"].get(resource.removesuffix("_gates"), 0)
                    elif resource in {"qubits", "temp_qubits"}:
                        observed = decision["max_concurrent_qubits"]
                    elif resource == "physical_qubits":
                        observed = decision["physical_allocations"]
                    elif resource == "logical_qubits":
                        observed = decision["logical_allocations"]
                    elif resource == "depth":
                        observed = decision["depth_upper_bound"]
                    elif resource == "gates":
                        observed = decision["gate_count"]
                    else:
                        observed = decision[resource]
                    if observed != actual:
                        raise AssertionError(f"{resource} expected {actual}, got {observed}")
                    diagnostic = None
                else:
                    if result.returncode == 0 or "error[R001]" not in result.stderr:
                        raise AssertionError(f"{resource} above limit did not return R001")
                    diagnostic = "R001"
                boundaries.append(
                    {
                        "relation": relation,
                        "actual": actual,
                        "limit": limit,
                        "diagnostic": diagnostic,
                        "status": "passed",
                    }
                )
            results.append({"resource": resource, "boundaries": boundaries, "status": "passed"})

        unknown = directory / "unknown.ket"
        unknown.write_text("entry operation unknown requires(unknown_capacity <= 1) {}\n")
        unknown_result = ketline("check", str(unknown))
        if unknown_result.returncode == 0 or "error[P005]" not in unknown_result.stderr:
            raise AssertionError("unknown structural resource did not fail closed")

    return {
        "schema": "ketline.structural-contract-validation.v1",
        "status": "passed",
        "resource_count": len(results),
        "boundary_count": len(results) * 3,
        "unknown_resource": {"diagnostic": "P005", "status": "passed"},
        "resources": results,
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
