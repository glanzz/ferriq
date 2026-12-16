---
myst:
  html_meta:
    description: "Quantum error mitigation tutorial in Python with Ferriq: readout error correction with a calibration matrix and zero-noise extrapolation by gate folding."
---

# Error mitigation

Today's hardware has too few qubits to correct every error, so most
experiments mitigate errors instead: they run extra circuits and use the
results to estimate what a noiseless device would have given. This
tutorial covers two common methods on a Bell state, whose ⟨Z₀Z₁⟩ should be
exactly 1:

- readout correction, which undoes wrong measurement results
- zero-noise extrapolation, which runs the circuit at higher noise and
  extrapolates back to zero

## Readout errors

Here the noise model has only readout errors worth noticing. `p01` is the
chance of reading 1 when the qubit is 0, and `p10` the chance of reading 0
when it is 1.

```python
import numpy as np
from ferriq import CircuitBuilder, Simulator, SimulatorConfig, HardwareNoiseModel

shots = 20000


def zz(counts):
    # <Z0 Z1>: +1 when the two bits agree, -1 when they differ
    total = sum(counts.values())
    return sum((1 if key[0] == key[1] else -1) * n for key, n in counts.items()) / total


readout = HardwareNoiseModel(2)
readout.set_readout_error(0, p01=0.03, p10=0.08)
readout.set_readout_error(1, p01=0.02, p10=0.06)
sim = Simulator(SimulatorConfig(noise_model=readout))

bell = CircuitBuilder(2)
bell.h(0)
bell.cx(0, 1)
raw = sim.run_with_shots(bell.build(), shots)
print("raw counts", dict(sorted(raw.items())))
print(f"raw <ZZ> = {zz(raw):.3f}   (ideal 1.000)")
```

```text
raw counts {'00': 9613, '01': 938, '10': 994, '11': 8455}
raw <ZZ> = 0.807   (ideal 1.000)
```

## Correcting the readout

Prepare each of the four basis states, measure it, and record how often
each result comes out. Column j of the matrix M holds the result
frequencies for prepared state j. The measured distribution is M times the
true one, so solving the linear system recovers an estimate of the true
distribution.

```python
labels = ["00", "01", "10", "11"]
M = np.zeros((4, 4))
for col, label in enumerate(labels):
    b = CircuitBuilder(2)
    for q in range(2):
        if label[-1 - q] == "1":
            b.x(q)
    counts = sim.run_with_shots(b.build(), shots)
    for row, measured in enumerate(labels):
        M[row, col] = counts.get(measured, 0) / shots

measured = np.array([raw.get(label, 0) / shots for label in labels])
corrected = dict(zip(labels, np.linalg.solve(M, measured)))
print("corrected", {k: round(float(v), 3) for k, v in corrected.items()})
print(f"corrected <ZZ> = {corrected['00'] + corrected['11'] - corrected['01'] - corrected['10']:.3f}")
```

```text
corrected {'00': 0.504, '01': 0.004, '10': 0.005, '11': 0.487}
corrected <ZZ> = 0.982
```

Most of the gap closes. What is left comes from the small gate errors that
`HardwareNoiseModel` includes by default, which readout correction can't
touch. For many qubits the full matrix gets too large, and libraries
assume the qubits' readout errors are independent so each qubit gets its
own 2 by 2 matrix.

## Zero-noise extrapolation

For gate errors, you can't make the device less noisy, but you can make
it noisier on purpose. Replacing one CNOT with three does the same thing
logically, because CNOT·CNOT is the identity, but triples the CNOT noise.
Run at noise scales 1, 3 and 5, fit a line, and read off the value at 0.

```python
gates = HardwareNoiseModel(2)
gates.set_two_qubit_gate(0, 1, fidelity=0.97, duration_us=0.3)
for q in range(2):
    gates.set_readout_error(q, p01=0.0, p10=0.0)
noisy = Simulator(SimulatorConfig(noise_model=gates))


def folded_bell(scale):
    b = CircuitBuilder(2)
    b.h(0)
    for _ in range(scale):
        b.cx(0, 1)
    return b.build()


scales = [1, 3, 5]
values = [zz(noisy.run_with_shots(folded_bell(s), shots)) for s in scales]
for s, v in zip(scales, values):
    print(f"noise x{s}: <ZZ> = {v:.3f}")

slope, intercept = np.polyfit(scales, values, 1)
print(f"extrapolated to zero noise: <ZZ> = {intercept:.3f}")
```

```text
noise x1: <ZZ> = 0.955
noise x3: <ZZ> = 0.875
noise x5: <ZZ> = 0.806
extrapolated to zero noise: <ZZ> = 0.990
```

The extrapolated value is closer to 1 than any of the measured ones. It
isn't exactly 1, because the Hadamard's own small error was not folded.

## Going further

- Combine both: correct the readout at each noise scale, then extrapolate.
- Fit a quadratic or an exponential instead of a line and compare.
- Fold every gate, not only the CNOT, and see how much of the remaining
  error goes away.
