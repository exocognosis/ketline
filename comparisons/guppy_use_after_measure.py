"""Deliberate Guppy use-after-measurement error for the comparison study."""

from guppylang import guppy
from guppylang.std.quantum import measure, qubit, x


@guppy
def use_after_measurement() -> None:
    q = qubit()
    measure(q)
    x(q)


use_after_measurement.check()
