---
myst:
  html_meta:
    description: "Run Qiskit circuits on Ferriq with FerriqSampler and FerriqEstimator, Qiskit V2 primitives backed by Ferriq's simulator, with limits and timings."
---

# Using Ferriq from Qiskit

`ferriq.qiskit` has two classes that follow Qiskit's V2 primitive
interfaces: `FerriqSampler` (a `BaseSamplerV2`) and `FerriqEstimator` (a
`BaseEstimatorV2`). Code written for Qiskit's `StatevectorSampler` or
`StatevectorEstimator` runs on Ferriq once you change the class it creates.

## Install

The bridge needs Qiskit 1.2 or later, which is an optional dependency:

```bash
pip install "ferriq[qiskit]"
```

Until the wheels are on PyPI, build one from the repository with
`maturin build --release` in `ferriq-py` and install it next to Qiskit.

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
level 0, so the gate sequence is kept as written. Each parameter set is then
bound to the translated circuit and Ferriq computes the final state vector.
The sampler draws shots from that state's probabilities. The estimator
evaluates the observable on the state with
`qiskit.quantum_info.Statevector`. Global phase is dropped, which changes
neither counts nor expectation values.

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

## Speed compared with Qiskit's primitives

`benchmarks/qiskit_primitives.py` times one `run()` call on each primitive
with the same input:

- Circuit: RY and RZ on every qubit followed by a CX chain, three times,
  then a final RY and RZ layer.
- 8 parameter sets per call.
- Estimator observable: the sum of Z⊗Z on neighbouring qubits plus 0.5 times
  the sum of X on every qubit.
- Sampler: every qubit measured, 1024 shots per parameter set.
- Each time is the median of 5 calls after one warm-up call.

Before timing, the script checks every estimator's values against
`Statevector` to 1e-10 and stops if one is off.

Estimator, seconds per `run()` call (lower is better):

| Qubits | Ferriq | StatevectorEstimator | Aer EstimatorV2 |
|-------:|-------:|---------------------:|----------------:|
| 8 | 0.010 | 0.026 | 0.009 |
| 12 | 0.022 | 0.047 | 0.024 |
| 16 | 0.147 | 0.647 | 0.117 |
| 20 | 2.18 | 9.47 | 1.07 |

Sampler, seconds per `run()` call (lower is better):

| Qubits | Ferriq | StatevectorSampler | Aer SamplerV2 |
|-------:|-------:|-------------------:|--------------:|
| 8 | 0.008 | 0.043 | 0.014 |
| 12 | 0.015 | 0.169 | 0.026 |
| 16 | 0.111 | 3.61 | 0.080 |
| 20 | 1.87 | 90.4 | 0.745 |

Against Qiskit's reference primitives, Ferriq is 2.2 to 4.4 times faster
for the estimator and 5 to 48 times faster for the sampler. Against Aer,
Ferriq is about even up to 12 qubits and slower from 16 qubits on: at 20
qubits Aer takes about half the time for the estimator and 40 percent of
the time for the sampler. For circuits of 16 qubits or more, Aer is faster
today.

Machine: 4-core Intel Xeon at 2.30 GHz, Linux x86_64, Python 3.13.18,
Qiskit 2.6.3, qiskit-aer 0.18.4, NumPy 2.5.5, Ferriq 0.1.0 built with
Rust 1.100.1 in release mode. Run on 13 December 2026.

To reproduce:

```bash
pip install "ferriq[qiskit]" qiskit-aer
python benchmarks/qiskit_primitives.py
python benchmarks/qiskit_primitives.py --json results.json
```

The script skips Aer if it is not installed. Times depend on the machine and
on the number of threads each library uses, so compare numbers from the same
run.
