"""Check the Qiskit V2 primitives against Qiskit's own state-vector ones."""

import numpy as np
import pytest

qiskit = pytest.importorskip("qiskit")

import ferriq  # noqa: E402
from ferriq.qiskit import FerriqEstimator, FerriqSampler, to_ferriq  # noqa: E402
from qiskit import ClassicalRegister, QuantumCircuit, QuantumRegister  # noqa: E402
from qiskit.circuit import Parameter  # noqa: E402
from qiskit.primitives import StatevectorEstimator, StatevectorSampler  # noqa: E402
from qiskit.quantum_info import SparsePauliOp, Statevector  # noqa: E402


def bell():
    qc = QuantumCircuit(2)
    qc.h(0)
    qc.cx(0, 1)
    return qc


def ansatz(num_qubits, reps):
    """RY and RZ layers with a CX ladder, built by hand so any Qiskit 1.2+ works."""
    qc = QuantumCircuit(num_qubits)
    for layer in range(reps + 1):
        for q in range(num_qubits):
            qc.ry(Parameter(f"y{layer}_{q}"), q)
            qc.rz(Parameter(f"z{layer}_{q}"), q)
        if layer < reps:
            for q in range(num_qubits - 1):
                qc.cx(q, q + 1)
    return qc


def ferriq_state(qc):
    return np.asarray(ferriq.Simulator().run(to_ferriq(qc)).state_vector)


@pytest.mark.parametrize(
    "build",
    [
        lambda q: q.ry(0.8, 0),
        lambda q: (q.ry(0.8, 0), q.rz(-2.7, 0), q.ry(1.9, 1)),
        lambda q: (q.u(0.3, 0.2, 0.1, 0), q.sdg(1), q.tdg(0), q.sx(1)),
        lambda q: (q.h(0), q.cry(0.5, 0, 1), q.cp(0.4, 1, 0), q.swap(0, 1)),
        lambda q: (q.rxx(0.3, 0, 1), q.ryy(0.2, 0, 1), q.rzz(0.1, 0, 1)),
    ],
)
def test_converted_circuit_matches_qiskit_state(build):
    qc = QuantumCircuit(2)
    build(qc)
    overlap = abs(np.vdot(ferriq_state(qc), Statevector(qc).data))
    assert overlap == pytest.approx(1.0, abs=1e-10)


def test_estimator_bell_values():
    evs = FerriqEstimator().run([(bell(), ["ZZ", "XX", "ZI"])]).result()[0].data.evs
    np.testing.assert_allclose(evs, [1.0, 1.0, 0.0], atol=1e-12)


def test_estimator_matches_statevector_estimator_with_parameters():
    circuit = ansatz(4, reps=2)
    values = np.random.default_rng(0).uniform(-np.pi, np.pi, (2, 3, circuit.num_parameters))
    hamiltonian = SparsePauliOp(["ZZII", "IXXI", "YIIY", "ZIZI"], [1.0, 0.5, -0.3, 0.2])
    pub = (circuit, hamiltonian, values)
    ours = FerriqEstimator().run([pub]).result()[0].data.evs
    ref = StatevectorEstimator().run([pub]).result()[0].data.evs
    assert ours.shape == (2, 3)
    np.testing.assert_allclose(ours, ref, atol=1e-10)


def test_estimator_broadcasts_observables():
    theta = Parameter("t")
    qc = QuantumCircuit(1)
    qc.ry(theta, 0)
    pub = (qc, [["Z"], ["X"]], [[0.0], [np.pi / 2], [np.pi]])
    evs = FerriqEstimator().run([pub]).result()[0].data.evs
    assert evs.shape == (2, 3)
    np.testing.assert_allclose(evs[0], [1.0, 0.0, -1.0], atol=1e-12)
    np.testing.assert_allclose(evs[1], [0.0, 1.0, 0.0], atol=1e-12)


def test_estimator_precision_adds_noise():
    pub = (bell(), "ZZ")
    evs = FerriqEstimator(seed=1).run([pub], precision=0.1).result()[0]
    assert evs.metadata["target_precision"] == 0.1
    assert evs.data.evs != pytest.approx(1.0, abs=1e-6)


def test_sampler_bell_counts():
    qc = bell()
    qc.measure_all()
    result = FerriqSampler(seed=1).run([qc], shots=2000).result()[0]
    counts = result.data.meas.get_counts()
    assert set(counts) == {"00", "11"}
    assert sum(counts.values()) == 2000
    assert abs(counts["00"] - 1000) < 150


def test_sampler_registers_and_parameters_match_statevector_sampler():
    qreg = QuantumRegister(3)
    alpha = ClassicalRegister(2, "alpha")
    beta = ClassicalRegister(1, "beta")
    qc = QuantumCircuit(qreg, alpha, beta)
    qc.h(0)
    qc.cx(0, 1)
    qc.cx(1, 2)
    qc.ry(Parameter("a"), 0)
    qc.rz(Parameter("b"), 0)
    qc.cx(1, 2)
    qc.cx(0, 1)
    qc.h(0)
    qc.measure([0, 1], alpha)
    qc.measure([2], beta)
    params = np.vstack([np.linspace(-np.pi, np.pi, 4), np.linspace(-1, 1, 4)]).T
    shots = 20000
    ours = FerriqSampler(seed=3).run([(qc, params)], shots=shots).result()[0].data
    ref = StatevectorSampler(seed=3).run([(qc, params)], shots=shots).result()[0].data
    assert ours.alpha.shape == (4,)
    assert ours.alpha.num_bits == 2
    assert ours.beta.num_bits == 1
    assert ours.alpha.num_shots == shots
    for name in ("alpha", "beta"):
        for i in range(4):
            a = getattr(ours, name).get_counts(i)
            b = getattr(ref, name).get_counts(i)
            for key in set(a) | set(b):
                assert abs(a.get(key, 0) - b.get(key, 0)) / shots < 0.03


def test_sampler_maps_qubits_to_bits():
    qc = QuantumCircuit(3, 2)
    qc.x(2)
    qc.measure(2, 0)
    qc.measure(0, 1)
    counts = FerriqSampler().run([qc], shots=10).result()[0].data.c.get_counts()
    assert counts == {"01": 10}


def test_sampler_seed_repeats():
    qc = QuantumCircuit(2)
    qc.h([0, 1])
    qc.measure_all()
    a = FerriqSampler(seed=5).run([qc], shots=50).result()[0].data.meas.get_bitstrings()
    b = FerriqSampler(seed=5).run([qc], shots=50).result()[0].data.meas.get_bitstrings()
    assert a == b


def test_mid_circuit_measurement_is_rejected():
    qc = QuantumCircuit(1, 1)
    qc.measure(0, 0)
    qc.x(0)
    with pytest.raises(ValueError, match="end of the circuit"):
        FerriqSampler().run([qc]).result()


def test_reset_is_rejected():
    qc = QuantumCircuit(1)
    qc.reset(0)
    with pytest.raises(ValueError, match="reset"):
        to_ferriq(qc)


def test_to_ferriq_needs_bound_parameters():
    qc = QuantumCircuit(1)
    qc.rx(Parameter("t"), 0)
    with pytest.raises(ValueError, match="Bind"):
        to_ferriq(qc)


def random_bound_ansatz(num_qubits, reps, seed):
    qc = ansatz(num_qubits, reps)
    rng = np.random.default_rng(seed)
    return qc.assign_parameters(rng.uniform(-np.pi, np.pi, qc.num_parameters))


@pytest.mark.parametrize("num_qubits", [3, 15])
def test_pauli_expectations_match_statevector(num_qubits):
    # 15 qubits takes the parallel path in Rust; 3 takes the serial one.
    from ferriq.qiskit import _pauli_masks
    from qiskit.quantum_info import Pauli

    qc = random_bound_ansatz(num_qubits, 2, seed=num_qubits)
    result = ferriq.Simulator().run(to_ferriq(qc))
    reference = Statevector(qc)
    rng = np.random.default_rng(0)
    labels = ["I" * num_qubits, "Y" * num_qubits] + [
        "".join(rng.choice(list("IXYZ"), num_qubits)) for _ in range(20)
    ]
    masks = [_pauli_masks(label) for label in labels]
    values = result.pauli_expectations([m[0] for m in masks], [m[1] for m in masks])
    for label, value in zip(labels, values):
        expected = reference.expectation_value(Pauli(label))
        assert value == pytest.approx(expected, abs=1e-12), label


def test_pauli_expectations_reject_bad_masks():
    result = ferriq.Simulator().run(to_ferriq(bell()))
    with pytest.raises(ValueError):
        result.pauli_expectations([1 << 2], [0])
    with pytest.raises(ValueError):
        result.pauli_expectations([1], [0, 0])


def test_estimator_matches_statevector_at_14_qubits():
    qc = ansatz(14, 2)
    terms = [("ZZ", [i, i + 1], 1.0) for i in range(13)] + [("Y", [i], 0.3) for i in range(14)]
    observable = SparsePauliOp.from_sparse_list(terms, num_qubits=14)
    params = np.random.default_rng(4).uniform(-np.pi, np.pi, (3, qc.num_parameters))
    ours = FerriqEstimator().run([(qc, observable, params)]).result()[0].data.evs
    ref = StatevectorEstimator().run([(qc, observable, params)]).result()[0].data.evs
    np.testing.assert_allclose(ours, ref, atol=1e-10)


def test_simulator_runs_an_empty_circuit():
    state = ferriq_state(QuantumCircuit(2))
    np.testing.assert_allclose(state, [1, 0, 0, 0])
