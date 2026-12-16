import math

import numpy as np
import pytest

import ferriq

BELL = """OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
creg c[2];
h q[0];
cx q[0], q[1];
measure q -> c;
"""


def test_parse_qasm_reads_circuit_and_measurements():
    program = ferriq.parse_qasm(BELL)
    assert program.circuit.num_qubits == 2
    assert program.circuit.gate_count == 2
    assert program.num_clbits == 2
    assert program.measurements == [(0, 0), (1, 1)]
    assert program.qregs == [("q", 0, 2)]
    assert program.cregs == [("c", 0, 2)]
    assert "measurements=2" in repr(program)


def test_registers_are_numbered_in_declaration_order():
    program = ferriq.parse_qasm(
        """OPENQASM 2.0;
include "qelib1.inc";
qreg a[1];
qreg b[2];
creg c[3];
x b[1];
measure a[0] -> c[0];
measure b[1] -> c[2];
"""
    )
    assert program.qregs == [("a", 0, 1), ("b", 1, 2)]
    assert program.measurements == [(0, 0), (2, 2)]
    probs = ferriq.Simulator().run(program.circuit).probabilities
    assert probs[0b100] == pytest.approx(1.0)


def test_circuit_from_qasm_simulates_bell_state():
    circuit = ferriq.Circuit.from_qasm(BELL)
    probs = ferriq.Simulator().run(circuit).probabilities
    assert probs[0] == pytest.approx(0.5)
    assert probs[3] == pytest.approx(0.5)


def test_parameterized_gates_and_pi_expressions():
    circuit = ferriq.Circuit.from_qasm(
        """OPENQASM 2.0;
include "qelib1.inc";
qreg q[1];
rx(pi/3) q[0];
"""
    )
    probs = ferriq.Simulator().run(circuit).probabilities
    assert probs[1] == pytest.approx(math.sin(math.pi / 6) ** 2)


def test_syntax_error_names_line_and_column():
    with pytest.raises(ferriq.QasmError, match=r"line 3, column 1: unknown gate 'foo'"):
        ferriq.parse_qasm("OPENQASM 2.0;\nqreg q[2];\nfoo q[0];\n")


def test_qasm_error_is_a_value_error():
    with pytest.raises(ValueError):
        ferriq.Circuit.from_qasm("not qasm")


def test_matches_qiskit_statevector():
    qiskit = pytest.importorskip("qiskit")
    from qiskit import qasm2
    from qiskit.circuit.random import random_circuit
    from qiskit.quantum_info import Statevector

    qc = random_circuit(4, 6, seed=11, max_operands=2)
    qc.remove_final_measurements()
    source = qasm2.dumps(qiskit.transpile(qc, basis_gates=["u3", "cx"]))

    ours = np.array(ferriq.Simulator().run(ferriq.Circuit.from_qasm(source)).state_vector)
    theirs = Statevector(qc).data
    assert abs(np.vdot(theirs, ours)) == pytest.approx(1.0, abs=1e-9)
