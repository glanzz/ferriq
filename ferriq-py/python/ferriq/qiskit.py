"""Run Qiskit circuits on Ferriq through Qiskit's V2 primitives.

This module needs Qiskit, which is an optional dependency::

    pip install "ferriq[qiskit]"

``FerriqSampler`` and ``FerriqEstimator`` follow Qiskit's ``BaseSamplerV2``
and ``BaseEstimatorV2`` interfaces, so code written for
``StatevectorSampler`` or ``StatevectorEstimator`` can switch to Ferriq by
changing the class it creates::

    from qiskit import QuantumCircuit
    from qiskit.quantum_info import SparsePauliOp
    from ferriq.qiskit import FerriqEstimator, FerriqSampler

    qc = QuantumCircuit(2)
    qc.h(0)
    qc.cx(0, 1)

    estimator = FerriqEstimator()
    ev = estimator.run([(qc, SparsePauliOp("ZZ"))]).result()[0].data.evs

    qc.measure_all()
    counts = FerriqSampler(seed=7).run([qc], shots=1000).result()[0].data.meas.get_counts()

How it works: each circuit is translated once to the gates Ferriq's Python
builder supports (h, x, y, z, s, t, rx, ry, rz, cx, cz, swap), each set of
parameter values is bound to that translated circuit, and Ferriq computes the
final state vector. Sampling and expectation values are then taken from that
state. Global phase is dropped, which changes neither counts nor expectation
values.

Limits: measurements must come at the end of the circuit. Mid-circuit
measurement, reset and classical control flow raise an error.
"""

from __future__ import annotations

from collections.abc import Iterable

import numpy as np

try:
    from qiskit import QuantumCircuit, transpile
    from qiskit.primitives import BaseEstimatorV2, BaseSamplerV2
    from qiskit.primitives.containers import (
        BitArray,
        DataBin,
        PrimitiveResult,
        PubResult,
        SamplerPubResult,
    )
    from qiskit.primitives.containers.estimator_pub import EstimatorPub
    from qiskit.primitives.containers.sampler_pub import SamplerPub
    from qiskit.primitives.primitive_job import PrimitiveJob
    from qiskit.quantum_info import SparsePauliOp, Statevector
except ImportError as exc:  # pragma: no cover - depends on the environment
    raise ImportError(
        "ferriq.qiskit needs Qiskit. Install it with: pip install 'ferriq[qiskit]'"
    ) from exc

from ._ferriq import Circuit, CircuitBuilder
from .simulation import Simulator

__all__ = ["FerriqSampler", "FerriqEstimator", "to_ferriq"]

# Gates the Python CircuitBuilder exposes. Qiskit translates everything else
# into these before Ferriq sees the circuit.
_ONE_QUBIT = {"h", "x", "y", "z", "s", "t"}
_ONE_QUBIT_ROTATION = {"rx", "ry", "rz"}
_TWO_QUBIT = {"cx", "cz", "swap"}
_SKIPPED = {"barrier", "delay", "id"}
_BASIS = sorted(_ONE_QUBIT | _ONE_QUBIT_ROTATION | _TWO_QUBIT)


def _translate(circuit: QuantumCircuit) -> QuantumCircuit:
    """Rewrite ``circuit`` into Ferriq's gate set, keeping parameters unbound."""
    return transpile(circuit, basis_gates=_BASIS, optimization_level=0)


def _check_supported(circuit: QuantumCircuit) -> None:
    for instruction in circuit.data:
        operation = instruction.operation
        if operation.name == "measure":
            raise ValueError(
                "Ferriq's Qiskit bridge only supports measurements at the end of the circuit"
            )
        if operation.name == "reset":
            raise ValueError("Ferriq's Qiskit bridge does not support reset")
        if getattr(operation, "condition", None) is not None or operation.name in {
            "if_else",
            "while_loop",
            "for_loop",
            "switch_case",
            "box",
        }:
            raise ValueError("Ferriq's Qiskit bridge does not support classical control flow")


def _build(circuit: QuantumCircuit) -> Circuit:
    """Build a Ferriq circuit from a bound circuit already in Ferriq's gate set."""
    builder = CircuitBuilder(circuit.num_qubits)
    for instruction in circuit.data:
        name = instruction.operation.name
        if name in _SKIPPED:
            continue
        qubits = [circuit.find_bit(q).index for q in instruction.qubits]
        if name in _ONE_QUBIT:
            getattr(builder, name)(qubits[0])
        elif name in _ONE_QUBIT_ROTATION:
            angle = instruction.operation.params[0]
            try:
                angle = float(angle)
            except TypeError as exc:
                raise ValueError(
                    f"Gate {name} on qubit {qubits[0]} has an unbound parameter"
                ) from exc
            getattr(builder, name)(qubits[0], angle)
        elif name in _TWO_QUBIT:
            getattr(builder, name)(qubits[0], qubits[1])
        else:
            raise ValueError(f"Ferriq's Qiskit bridge cannot run the gate '{name}'")
    return builder.build()


def to_ferriq(circuit: QuantumCircuit) -> Circuit:
    """Convert a Qiskit circuit with no free parameters into a Ferriq circuit.

    Final measurements are dropped, since a Ferriq circuit holds gates only.
    Gates outside Ferriq's set are translated by Qiskit first.
    """
    if circuit.parameters:
        raise ValueError("Bind the circuit's parameters before converting it")
    stripped = circuit.remove_final_measurements(inplace=False)
    _check_supported(stripped)
    return _build(_translate(stripped))


def _final_state(simulator: Simulator, bound: QuantumCircuit) -> np.ndarray:
    return np.asarray(simulator.run(_build(bound)).state_vector)


def _pauli_masks(label: str) -> tuple[int, int] | None:
    """X and Z bit masks for a Pauli label such as "XIZ" (qubit 0 is the last
    character). Returns None for a label with any other character."""
    x_mask = 0
    z_mask = 0
    for qubit, char in enumerate(reversed(label)):
        if char == "X":
            x_mask |= 1 << qubit
        elif char == "Z":
            z_mask |= 1 << qubit
        elif char == "Y":
            x_mask |= 1 << qubit
            z_mask |= 1 << qubit
        elif char != "I":
            return None
    return x_mask, z_mask


def _expectation(result, observable: dict, num_qubits: int) -> complex:
    """<psi|O|psi> for an observable given as {Pauli label: coefficient}."""
    labels = list(observable)
    coeffs = np.array([observable[label] for label in labels], dtype=complex)
    masks = [_pauli_masks(label) for label in labels]
    if num_qubits <= 63 and all(mask is not None for mask in masks):
        values = result.pauli_expectations([m[0] for m in masks], [m[1] for m in masks])
        return complex(np.dot(coeffs, values))
    operator = SparsePauliOp(labels, coeffs)
    return complex(Statevector(np.asarray(result.state_vector)).expectation_value(operator))


def _final_measurement_map(circuit: QuantumCircuit) -> dict[int, int]:
    """Map each classical bit index to the qubit measured into it at the end."""
    active_qubits = set(range(circuit.num_qubits))
    active_clbits = set(range(circuit.num_clbits))
    mapping: dict[int, int] = {}
    for instruction in reversed(circuit.data):
        name = instruction.operation.name
        if name == "measure":
            clbit = circuit.find_bit(instruction.clbits[0]).index
            qubit = circuit.find_bit(instruction.qubits[0]).index
            if clbit in active_clbits and qubit in active_qubits:
                mapping[clbit] = qubit
                active_clbits.discard(clbit)
        elif name not in {"barrier", "delay"}:
            for q in instruction.qubits:
                active_qubits.discard(circuit.find_bit(q).index)
        if not active_clbits or not active_qubits:
            break
    return mapping


def _rng(seed: np.random.Generator | int | None) -> np.random.Generator:
    if isinstance(seed, np.random.Generator):
        return seed
    return np.random.default_rng(seed)


class FerriqSampler(BaseSamplerV2):
    """Qiskit ``BaseSamplerV2`` that simulates circuits with Ferriq.

    Args:
        default_shots: Shots per parameter set when ``run`` is not given any.
        seed: Seed or ``numpy.random.Generator`` used to draw samples.
    """

    def __init__(
        self,
        *,
        default_shots: int = 1024,
        seed: np.random.Generator | int | None = None,
    ):
        self._default_shots = default_shots
        self._seed = seed
        self._simulator = Simulator()

    @property
    def default_shots(self) -> int:
        return self._default_shots

    @property
    def seed(self) -> np.random.Generator | int | None:
        return self._seed

    def run(self, pubs: Iterable, *, shots: int | None = None) -> PrimitiveJob:
        if shots is None:
            shots = self._default_shots
        coerced = [SamplerPub.coerce(pub, shots) for pub in pubs]
        job = PrimitiveJob(self._run, coerced)
        job._submit()
        return job

    def _run(self, pubs: list[SamplerPub]) -> PrimitiveResult:
        rng = _rng(self._seed)
        results = [self._run_pub(pub, rng) for pub in pubs]
        return PrimitiveResult(results, metadata={"version": 2})

    def _run_pub(self, pub: SamplerPub, rng: np.random.Generator) -> SamplerPubResult:
        circuit = pub.circuit
        clbit_to_qubit = _final_measurement_map(circuit)
        stripped = circuit.remove_final_measurements(inplace=False)
        _check_supported(stripped)
        translated = _translate(stripped)
        bound_circuits = pub.parameter_values.bind_all(translated)

        # For each classical register, the qubit behind each of its bits
        # (None for a bit that no final measurement writes to).
        registers = []
        for creg in circuit.cregs:
            qubits = []
            for bit in creg:
                clbit = circuit.find_bit(bit).index
                qubits.append(clbit_to_qubit.get(clbit))
            registers.append((creg.name, qubits))

        shape = bound_circuits.shape
        arrays = {
            name: np.zeros(shape + (pub.shots, len(qubits)), dtype=bool)
            for name, qubits in registers
        }
        for index, bound in np.ndenumerate(bound_circuits):
            probabilities = np.abs(_final_state(self._simulator, bound)) ** 2
            probabilities /= probabilities.sum()
            outcomes = rng.choice(len(probabilities), size=pub.shots, p=probabilities)
            for name, qubits in registers:
                for position, qubit in enumerate(qubits):
                    if qubit is not None:
                        arrays[name][index + (slice(None), position)] = (outcomes >> qubit) & 1

        data = {
            name: BitArray.from_bool_array(arrays[name], order="little") for name, _ in registers
        }
        return SamplerPubResult(
            DataBin(**data, shape=pub.shape),
            metadata={"shots": pub.shots, "circuit_metadata": circuit.metadata},
        )


class FerriqEstimator(BaseEstimatorV2):
    """Qiskit ``BaseEstimatorV2`` that computes expectation values with Ferriq.

    Expectation values are exact unless a precision above zero is given, in
    which case Gaussian noise with that standard deviation is added, as
    Qiskit's ``StatevectorEstimator`` does.

    Args:
        default_precision: Precision used when ``run`` is not given one.
        seed: Seed or ``numpy.random.Generator`` for the added noise.
    """

    def __init__(
        self,
        *,
        default_precision: float = 0.0,
        seed: np.random.Generator | int | None = None,
    ):
        self._default_precision = default_precision
        self._seed = seed
        self._simulator = Simulator()

    @property
    def default_precision(self) -> float:
        return self._default_precision

    @property
    def seed(self) -> np.random.Generator | int | None:
        return self._seed

    def run(self, pubs: Iterable, *, precision: float | None = None) -> PrimitiveJob:
        if precision is None:
            precision = self._default_precision
        coerced = [EstimatorPub.coerce(pub, precision) for pub in pubs]
        job = PrimitiveJob(self._run, coerced)
        job._submit()
        return job

    def _run(self, pubs: list[EstimatorPub]) -> PrimitiveResult:
        rng = _rng(self._seed)
        return PrimitiveResult([self._run_pub(pub, rng) for pub in pubs], metadata={"version": 2})

    def _run_pub(self, pub: EstimatorPub, rng: np.random.Generator) -> PubResult:
        _check_supported(pub.circuit)
        translated = _translate(pub.circuit)
        bound_circuits = pub.parameter_values.bind_all(translated)
        circuits, observables = np.broadcast_arrays(bound_circuits, pub.observables)

        # The same bound circuit can appear many times after broadcasting
        # against several observables, so simulate each one once and take all
        # of its expectation values while its state is in hand.
        groups: dict[int, tuple[QuantumCircuit, list[tuple[int, ...]]]] = {}
        for index in np.ndindex(*circuits.shape):
            bound = circuits[index]
            groups.setdefault(id(bound), (bound, []))[1].append(index)

        evs = np.zeros(circuits.shape, dtype=np.float64)
        stds = np.zeros(circuits.shape, dtype=np.float64)
        num_qubits = pub.circuit.num_qubits
        for bound, indices in groups.values():
            result = self._simulator.run(_build(bound))
            for index in indices:
                value = np.real_if_close(_expectation(result, observables[index], num_qubits))
                if pub.precision != 0:
                    if not np.isreal(value):
                        raise ValueError("The operator is not Hermitian, so noise cannot be added")
                    value = rng.normal(value, pub.precision)
                evs[index] = np.real(value)

        return PubResult(
            DataBin(evs=evs, stds=stds, shape=evs.shape),
            metadata={"target_precision": pub.precision, "circuit_metadata": pub.circuit.metadata},
        )
