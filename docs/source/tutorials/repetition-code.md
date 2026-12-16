---
myst:
  html_meta:
    description: "Quantum error correction tutorial in Python with Ferriq: encode a logical qubit in a three-qubit repetition code, measure the syndrome and correct bit flips."
---

# Error correction with a repetition code

Quantum error correction spreads one logical qubit over several physical
qubits, so that an error on one of them can be found and undone. Hardware
groups now report logical qubits built this way, and the smallest example
of the idea is the three-qubit repetition code. It protects against bit
flips, which are X errors.

In this tutorial you encode a logical 1, flip some qubits on purpose,
measure which checks fail, fix the qubit they point to, and see how often
the logical value survives.

## The circuit

Qubits 0, 1 and 2 hold the data. Qubits 3 and 4 are ancillas that record two
parity checks: whether qubits 0 and 1 agree, and whether qubits 1 and 2
agree. The pair of check results is called the syndrome.

```python
import numpy as np
from ferriq import CircuitBuilder, Simulator, SimulatorConfig


def repetition_circuit(errors):
    """Encode logical 1, flip the qubits in `errors`, then measure the syndrome."""
    b = CircuitBuilder(5)
    # Encode |1> as |111> on data qubits 0, 1 and 2
    b.x(0)
    b.cx(0, 1)
    b.cx(0, 2)
    # Bit-flip errors
    for q in errors:
        b.x(q)
    # Parity checks: ancilla 3 = q0 xor q1, ancilla 4 = q1 xor q2
    b.cx(0, 3)
    b.cx(1, 3)
    b.cx(1, 4)
    b.cx(2, 4)
    return b.build()


def bit(key, q):
    # Qubit 0 is the rightmost character of a counts key
    return int(key[-1 - q])


sim = Simulator()
counts = sim.run_with_shots(repetition_circuit([1]), 1)
key = next(iter(counts))
print("measured", key, "syndrome", (bit(key, 3), bit(key, 4)))
```

```text
measured 11101 syndrome (1, 1)
```

With qubit 1 flipped, both checks fail, because qubit 1 is in both of them.

## Decoding

Each syndrome points to one qubit: (1, 0) means qubit 0, (1, 1) means
qubit 1, and (0, 1) means qubit 2. A syndrome of (0, 0) means nothing to
fix.

```python
FLIP = {(1, 0): 0, (1, 1): 1, (0, 1): 2}


def decode(key):
    data = [bit(key, q) for q in range(3)]
    syndrome = (bit(key, 3), bit(key, 4))
    if syndrome in FLIP:
        data[FLIP[syndrome]] ^= 1
    return data


print("corrected", decode(key))
```

```text
corrected [1, 1, 1]
```

## How often the code fails

Now flip each data qubit with probability `p`, independently, and count how
often the corrected value is wrong. The code fails only when two or three
qubits flip, so the logical error rate should be close to
3p² − 2p³, which is smaller than `p` whenever `p` is below one half.

```python
rng = np.random.default_rng(1)


def logical_error_rate(p, trials=4000):
    failures = 0
    for _ in range(trials):
        errors = [q for q in range(3) if rng.random() < p]
        key = next(iter(sim.run_with_shots(repetition_circuit(errors), 1)))
        if decode(key) != [1, 1, 1]:
            failures += 1
    return failures / trials


for p in [0.01, 0.05, 0.1, 0.2, 0.3]:
    measured = logical_error_rate(p)
    predicted = 3 * p**2 - 2 * p**3
    print(f"p = {p:.2f}   logical error {measured:.3f}   formula {predicted:.3f}")
```

```text
p = 0.01   logical error 0.000   formula 0.000
p = 0.05   logical error 0.010   formula 0.007
p = 0.10   logical error 0.026   formula 0.028
p = 0.20   logical error 0.101   formula 0.104
p = 0.30   logical error 0.208   formula 0.216
```

At p = 0.1 a single unprotected qubit fails 10% of the time, and the
encoded one fails about 3% of the time.

## When the checks are noisy too

So far only the data qubits had errors. On hardware the CNOTs and the
readout of the ancillas also fail. A hardware noise model adds that:

```python
from ferriq import HardwareNoiseModel

noise = HardwareNoiseModel(5)
for q1, q2 in [(0, 1), (0, 2), (0, 3), (1, 3), (1, 4), (2, 4)]:
    noise.set_two_qubit_gate(q1, q2, fidelity=0.99, duration_us=0.3)
noisy = Simulator(SimulatorConfig(noise_model=noise))

shots = 4000
counts = noisy.run_with_shots(repetition_circuit([]), shots)
failures = sum(n for key, n in counts.items() if decode(key) != [1, 1, 1])
print(f"no injected flips, noisy gates: logical error {failures / shots:.3f}")
```

```text
no injected flips, noisy gates: logical error 0.128
```

With no flips injected at all, the logical value is now wrong more than
one time in ten. Six CNOTs at 99% fidelity and a 1 to 2% readout error on each of
the five qubits add up, and a wrong ancilla reading makes the decoder flip a
qubit that was fine. This is why real codes repeat the syndrome
measurement several times and only help once the physical error rate is
below a threshold.

## Going further

- Protect against phase flips instead by putting a Hadamard on each data
  qubit before and after the error step.
- Measure the syndrome twice and only correct when both rounds agree.
- Try the hardware presets, such as `HardwareNoiseModel.ibm_washington()`.
