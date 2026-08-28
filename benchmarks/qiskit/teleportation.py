from qiskit import QuantumCircuit


def build_teleportation() -> QuantumCircuit:
    circuit = QuantumCircuit(3, 3)
    circuit.x(0)
    circuit.h(1)
    circuit.cx(1, 2)
    circuit.cx(0, 1)
    circuit.h(0)
    circuit.measure(0, 0)
    circuit.measure(1, 1)

    with circuit.if_test((circuit.clbits[1], True)):
        circuit.x(2)
    with circuit.if_test((circuit.clbits[0], True)):
        circuit.z(2)

    circuit.measure(2, 2)
    return circuit


if __name__ == "__main__":
    print(build_teleportation())
