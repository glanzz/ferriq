---
myst:
  html_meta:
    description: "Run Qiskit circuits on Ferriq with FerriqSampler and FerriqEstimator, Qiskit V2 primitives backed by Ferriq's simulator, and their limits."
---

# Using Ferriq from Qiskit

`ferriq.qiskit` has two classes that follow Qiskit's V2 primitive
interfaces: `FerriqSampler` (a `BaseSamplerV2`) and `FerriqEstimator` (a
`BaseEstimatorV2`). Code written for Qiskit's `StatevectorSampler` or
`StatevectorEstimator` runs on Ferriq once you change the class it creates.

## Install

The bridge needs Qiskit 1.2 or a 2.x release, which is an optional dependency:

```bash
pip install "ferriq[qiskit]"
```

On macOS this builds Ferriq from source until the macOS wheels are
published, so install Rust first. [Installation](../getting-started/installation.md)
has the details.

## Estimator

```python
from qiskit import QuantumCircuit
from qiskit.circuit import Parameter
from qiskit.quantum_info import SparsePauliOp
from ferriq.qiskit import FerriqEstimator

theta = Parameter("theta")
qc = QuantumCircuit(2)
qc.ry(theta, 0)
qc.cx(0, 1)

observable = SparsePauliOp(["ZZ", "XI"], coeffs=[1.0, 0.5])
estimator = FerriqEstimator()
result = estimator.run([(qc, observable, [[0.1], [0.7], [1.3]])]).result()
print(result[0].data.evs)  # one value per parameter set
```

Parameter sweeps and arrays of observables broadcast the same way they do in
Qiskit. Values are exact by default. Pass `precision` to `run` (or
`default_precision` to the constructor) to add Gaussian noise with that
standard deviation, as `StatevectorEstimator` does, and `seed` to make that
noise repeatable.

## Sampler

```python
from qiskit import QuantumCircuit
from ferriq.qiskit import FerriqSampler

qc = QuantumCircuit(3)
qc.h(0)
qc.cx(0, 1)
qc.cx(1, 2)
qc.measure_all()

sampler = FerriqSampler(seed=7)
counts = sampler.run([qc], shots=1000).result()[0].data.meas.get_counts()
```

Each classical register gets its own `BitArray` under its name, as in
Qiskit. `default_shots` (1024) is used when `run` gets no `shots`.

## Converting a single circuit

`to_ferriq(circuit)` returns a Ferriq `Circuit` you can pass to
`ferriq.Simulator` directly. Final measurements are dropped, since a Ferriq
`Circuit` holds gates only. Bind all parameters first; an unbound circuit
raises `ValueError`.

## How it works

Each circuit is transpiled once to the gates Ferriq's Python builder
supports (h, x, y, z, s, t, rx, ry, rz, cx, cz, swap) with optimization
level 0. Each parameter set is then bound to the translated circuit, and
Ferriq's simulator fuses neighbouring gates and computes the final state
vector, with the GIL released. The sampler draws shots from that state's
probabilities. The estimator takes each Pauli term's expectation value from
the state in Rust, and simulates each parameter set once for all the
observables paired with it. Global phase is dropped, which changes neither
counts nor expectation values.

Ferriq uses the same bit order as Qiskit: qubit 0 is the least significant
bit, so bitstrings and Pauli labels read the same way on both.

## Limits

- Measurements must come at the end of the circuit. Mid-circuit
  measurement raises `ValueError`.
- `reset` and classical control flow (`if_else`, `while_loop`, `for_loop`,
  `switch_case`) raise `ValueError`.
- Simulation is a noiseless state vector. Noise models from `ferriq.noise`
  are not used by these classes.
- The state vector has to fit in memory: 2^n complex numbers, 16 MiB at
  20 qubits and 16 GiB at 30.
