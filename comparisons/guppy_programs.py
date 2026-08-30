"""Guppy forms of the Ketline 1.1 publication demonstrations."""

from guppylang import guppy
from guppylang.std.angles import pi
from guppylang.std.builtins import control, dagger, output
from guppylang.std.quantum import cx, cz, h, measure, qubit, ry, x, z


@guppy
def phase_estimation() -> None:
    control_qubit, target = qubit(), qubit()
    ry(target, pi)
    h(control_qubit)
    with control(control_qubit):
        z(target)
    with dagger:
        h(control_qubit)
    output("phase", measure(control_qubit).read())
    output("eigenstate", measure(target).read())


@guppy
def grover_two_qubit() -> None:
    q0, q1 = qubit(), qubit()
    h(q0)
    h(q1)
    cz(q0, q1)
    h(q0)
    h(q1)
    x(q0)
    x(q1)
    cz(q0, q1)
    x(q0)
    x(q1)
    h(q0)
    h(q1)
    output("r0", measure(q0).read())
    output("r1", measure(q1).read())


@guppy
def repetition_code_correction() -> None:
    q0, q1, q2, syndrome0, syndrome1 = (
        qubit(),
        qubit(),
        qubit(),
        qubit(),
        qubit(),
    )
    x(q0)
    cx(q0, q1)
    cx(q0, q2)
    x(q1)
    cx(q0, syndrome0)
    cx(q1, syndrome0)
    cx(q1, syndrome1)
    cx(q2, syndrome1)
    s0 = measure(syndrome0).read()
    s1 = measure(syndrome1).read()
    if s0:
        if s1:
            x(q1)
        else:
            x(q0)
    elif s1:
        x(q2)
    output("r0", measure(q0).read())
    output("r1", measure(q1).read())
    output("r2", measure(q2).read())


PROGRAMS = [phase_estimation, grover_two_qubit, repetition_code_correction]


if __name__ == "__main__":
    for name, program in zip(
        ["phase_estimation", "grover_two_qubit", "repetition_code_correction"],
        PROGRAMS,
        strict=True,
    ):
        program.check()
        print(f"checked {name}")
