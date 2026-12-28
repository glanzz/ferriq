"""Tests for Circuit and CircuitBuilder"""

import cmath
import math

import numpy as np
import pytest
import ferriq


class TestCircuitBuilder:
    """Tests for CircuitBuilder"""

    def test_create_empty_circuit(self):
        """Test creating an empty circuit"""
        builder = ferriq.CircuitBuilder(3)
        circuit = builder.build()
        assert circuit.num_qubits == 3
        assert circuit.gate_count == 0
        assert circuit.depth == 0

    def test_single_gate(self):
        """Test adding a single gate"""
        builder = ferriq.CircuitBuilder(1)
        builder.h(0)
        circuit = builder.build()
        assert circuit.gate_count == 1
        assert circuit.depth == 1

    def test_bell_state(self):
        """Test creating a Bell state circuit"""
        builder = ferriq.CircuitBuilder(2)
        builder.h(0)
        builder.cx(0, 1)
        circuit = builder.build()

        assert circuit.num_qubits == 2
        assert circuit.gate_count == 2
        assert circuit.depth == 2

    def test_ghz_state(self):
        """Test creating a GHZ state"""
        builder = ferriq.CircuitBuilder(3)
        builder.h(0)
        builder.cx(0, 1)
        builder.cx(0, 2)
        circuit = builder.build()

        assert circuit.num_qubits == 3
        assert circuit.gate_count == 3

    def test_all_single_qubit_gates(self):
        """Test all single-qubit gates"""
        builder = ferriq.CircuitBuilder(6)
        builder.h(0)
        builder.x(1)
        builder.y(2)
        builder.z(3)
        builder.s(4)
        builder.t(5)
        circuit = builder.build()

        assert circuit.gate_count == 6

    def test_two_qubit_gates(self):
        """Test two-qubit gates"""
        builder = ferriq.CircuitBuilder(3)
        builder.cx(0, 1)
        builder.cz(1, 2)
        builder.swap(0, 2)
        circuit = builder.build()

        assert circuit.gate_count == 3

    def test_rotation_gates(self):
        """Test rotation gates"""
        import math
        builder = ferriq.CircuitBuilder(3)
        builder.rx(0, math.pi / 4)
        builder.ry(1, math.pi / 2)
        builder.rz(2, math.pi)
        circuit = builder.build()

        assert circuit.gate_count == 3

    def test_invalid_qubit(self):
        """Test that invalid qubit indices raise errors"""
        builder = ferriq.CircuitBuilder(2)
        with pytest.raises(ferriq.InvalidQubitError):
            builder.h(5)

    def test_duplicate_qubit_in_two_qubit_gate(self):
        """Test that using same qubit for control and target raises error"""
        builder = ferriq.CircuitBuilder(2)
        with pytest.raises(ferriq.QuantumException):
            builder.cx(0, 0)

    @pytest.mark.parametrize(
        "name, args",
        [
            ("sdg", (0,)),
            ("tdg", (0,)),
            ("sx", (0,)),
            ("p", (0, 0.3)),
            ("ccx", (0, 1, 2)),
            ("cswap", (0, 1, 2)),
            ("rzz", (0, 1, 0.3)),
        ],
    )
    def test_gate_count_increases(self, name, args):
        """Test that each call adds one gate"""
        builder = ferriq.CircuitBuilder(3)
        getattr(builder, name)(*args)
        assert builder.build().gate_count == 1
        getattr(builder, name)(*args)
        assert builder.build().gate_count == 2

    @pytest.mark.parametrize(
        "name, args",
        [
            ("sdg", (3,)),
            ("tdg", (3,)),
            ("sx", (3,)),
            ("p", (3, 0.3)),
            ("ccx", (3, 1, 2)),
            ("ccx", (0, 3, 2)),
            ("ccx", (0, 1, 3)),
            ("cswap", (3, 1, 2)),
            ("cswap", (0, 3, 2)),
            ("cswap", (0, 1, 3)),
            ("rzz", (3, 1, 0.3)),
            ("rzz", (0, 3, 0.3)),
        ],
    )
    def test_out_of_range_qubit(self, name, args):
        """Test that every qubit argument is range checked"""
        builder = ferriq.CircuitBuilder(3)
        with pytest.raises(ferriq.InvalidQubitError):
            getattr(builder, name)(*args)

    @pytest.mark.parametrize(
        "name, args, expected",
        [
            ("sdg", (), [1, -1j]),
            ("tdg", (), [1, cmath.exp(-0.25j * math.pi)]),
            ("p", (0.3,), [1, cmath.exp(0.3j)]),
        ],
    )
    def test_phase_gates_on_plus_state(self, name, args, expected):
        """Test the phase each gate gives to |1>"""
        builder = ferriq.CircuitBuilder(1)
        builder.h(0)
        getattr(builder, name)(0, *args)
        state = ferriq.Simulator().run(builder.build()).state_vector
        np.testing.assert_allclose(state, np.array(expected) / math.sqrt(2), atol=1e-10)

    def test_sx(self):
        """Test sx on |0>, and that applying it twice gives X"""
        builder = ferriq.CircuitBuilder(1)
        builder.sx(0)
        state = ferriq.Simulator().run(builder.build()).state_vector
        np.testing.assert_allclose(state, [0.5 + 0.5j, 0.5 - 0.5j], atol=1e-10)

        builder.sx(0)
        state = ferriq.Simulator().run(builder.build()).state_vector
        np.testing.assert_allclose(state, [0, 1], atol=1e-10)

    def test_rzz(self):
        """Test that rzz gives equal and unequal bits opposite phases"""
        theta = 0.3
        builder = ferriq.CircuitBuilder(2)
        builder.h(0)
        builder.h(1)
        builder.rzz(0, 1, theta)
        state = ferriq.Simulator().run(builder.build()).state_vector
        equal, unequal = cmath.exp(-0.5j * theta), cmath.exp(0.5j * theta)
        np.testing.assert_allclose(
            state, np.array([equal, unequal, unequal, equal]) / 2, atol=1e-10
        )

    @pytest.mark.parametrize("bits", range(8))
    def test_ccx_truth_table(self, bits):
        """Test that ccx flips the target only when both controls are 1"""
        builder = ferriq.CircuitBuilder(3)
        for qubit in range(3):
            if bits >> qubit & 1:
                builder.x(qubit)
        builder.ccx(0, 1, 2)
        result = ferriq.Simulator().run(builder.build())
        expected = bits ^ 0b100 if bits & 0b011 == 0b011 else bits
        assert result.probabilities[expected] == pytest.approx(1)

    @pytest.mark.parametrize("bits", range(8))
    def test_cswap_truth_table(self, bits):
        """Test that cswap swaps the targets only when the control is 1"""
        builder = ferriq.CircuitBuilder(3)
        for qubit in range(3):
            if bits >> qubit & 1:
                builder.x(qubit)
        builder.cswap(0, 1, 2)
        result = ferriq.Simulator().run(builder.build())
        expected = {0b011: 0b101, 0b101: 0b011}.get(bits, bits)
        assert result.probabilities[expected] == pytest.approx(1)

    def test_repr(self):
        """Test string representation"""
        builder = ferriq.CircuitBuilder(2)
        assert "CircuitBuilder" in repr(builder)
        assert "2" in repr(builder)


class TestCircuit:
    """Tests for Circuit (read-only)"""

    @pytest.fixture
    def simple_circuit(self):
        """Create a simple circuit for testing"""
        builder = ferriq.CircuitBuilder(2)
        builder.h(0)
        builder.cx(0, 1)
        return builder.build()

    def test_properties(self, simple_circuit):
        """Test circuit properties"""
        assert simple_circuit.num_qubits == 2
        assert simple_circuit.gate_count == 2
        assert simple_circuit.depth == 2

    def test_repr(self, simple_circuit):
        """Test circuit string representation"""
        repr_str = repr(simple_circuit)
        assert "Circuit" in repr_str
        assert "qubits=2" in repr_str
        assert "gates=2" in repr_str

    def test_str_ascii(self, simple_circuit):
        """Test ASCII circuit diagram"""
        ascii_str = str(simple_circuit)
        assert "q0" in ascii_str
        assert "q1" in ascii_str
        assert "H" in ascii_str  # Hadamard gate
        assert "●" in ascii_str or "C" in ascii_str  # Control
        assert "⊕" in ascii_str or "X" in ascii_str  # Target

    def test_to_ascii(self, simple_circuit):
        """Test to_ascii method"""
        ascii_diagram = simple_circuit.to_ascii()
        assert isinstance(ascii_diagram, str)
        assert len(ascii_diagram) > 0


class TestMultipleBuilds:
    """Test that builder can be used multiple times"""

    def test_build_multiple_times(self):
        """Test calling build() multiple times"""
        builder = ferriq.CircuitBuilder(2)
        builder.h(0)

        circuit1 = builder.build()
        circuit2 = builder.build()

        # Both should have same properties
        assert circuit1.num_qubits == circuit2.num_qubits
        assert circuit1.gate_count == circuit2.gate_count

    def test_modify_after_build(self):
        """Test modifying builder after build"""
        builder = ferriq.CircuitBuilder(2)
        builder.h(0)
        circuit1 = builder.build()

        # Add more gates
        builder.cx(0, 1)
        circuit2 = builder.build()

        # Second circuit should have more gates
        assert circuit2.gate_count > circuit1.gate_count
