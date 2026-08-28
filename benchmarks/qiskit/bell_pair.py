from qiskit import QuantumCircuit


def build_bell_pair() -> QuantumCircuit:
    circuit = QuantumCircuit(2, 2)
    circuit.h(0)
    circuit.cx(0, 1)
    circuit.measure(0, 0)
    circuit.measure(1, 1)
    return circuit


if __name__ == "__main__":
    print(build_bell_pair())
