---
myst:
  html_meta:
    description: "Random circuit sampling tutorial in Python with Ferriq: compute the linear cross-entropy benchmark (XEB) and watch gate noise lower it as circuits get deeper."
---

# Random circuit sampling

Random circuit sampling is the task behind several quantum advantage
claims: run a random circuit, collect bitstrings, and show that they follow
the circuit's ideal distribution better than chance. The score most
experiments use is the linear cross-entropy benchmark, or XEB. This
tutorial computes it on six qubits, first with perfect samples and then
with noisy ones.

## A random circuit

Each layer applies random X and Z rotations to every qubit, then CZ gates
on neighbouring pairs, alternating between even and odd pairs.

```python
import numpy as np
from ferriq import CircuitBuilder, Simulator, SimulatorConfig, HardwareNoiseModel

n = 6
rng = np.random.default_rng(2026)


def random_circuit(depth):
    b = CircuitBuilder(n)
    for layer in range(depth):
        for q in range(n):
            b.rx(q, rng.uniform(0, 2 * np.pi))
            b.rz(q, rng.uniform(0, 2 * np.pi))
        for q in range(layer % 2, n - 1, 2):
            b.cz(q, q + 1)
    return b.build()


circuit = random_circuit(depth=12)
ideal = Simulator().run(circuit).probabilities
print("largest ideal probabilities", np.round(np.sort(ideal)[-3:], 4))
```

```text
largest ideal probabilities [0.0664 0.0812 0.0926]
```

A uniform distribution over 64 bitstrings would give each one 0.0156. The
random circuit makes some bitstrings several times more likely than
others, and good samples land on those more often.

## The XEB score

Linear XEB averages the ideal probability of each sampled bitstring. Here
it is scaled so that samples from the ideal distribution score 1 and
uniformly random bitstrings score 0. Counts keys are read as binary
numbers, which gives the basis index because qubit 0 is the rightmost
character.

```python
def xeb_fidelity(counts, ideal):
    shots = sum(counts.values())
    mean = sum(ideal[int(key, 2)] * c for key, c in counts.items()) / shots
    return (2**n * mean - 1) / (2**n * np.sum(ideal**2) - 1)


clean = Simulator().run_with_shots(circuit, 3000)
print(f"noiseless samples: XEB = {xeb_fidelity(clean, ideal):.3f}")
```

```text
noiseless samples: XEB = 0.992
```

## Noise lowers the score

With 98% fidelity on every CZ, each layer loses a little more of the
signal, and the score falls as the circuit gets deeper.

```python
noise = HardwareNoiseModel(n)
for q in range(n - 1):
    noise.set_two_qubit_gate(q, q + 1, fidelity=0.98, duration_us=0.3)
noisy_sim = Simulator(SimulatorConfig(noise_model=noise))

for depth in [4, 8, 12, 16, 20]:
    c = random_circuit(depth)
    ideal = Simulator().run(c).probabilities
    counts = noisy_sim.run_with_shots(c, 3000)
    print(f"depth {depth:2d}: XEB = {xeb_fidelity(counts, ideal):.3f}")
```

```text
depth  4: XEB = 0.834
depth  8: XEB = 0.695
depth 12: XEB = 0.491
depth 16: XEB = 0.330
depth 20: XEB = 0.300
```

Large experiments use this decay the other way round: from the XEB of a
deep circuit they estimate the circuit's overall fidelity, which is close
to the product of the fidelities of all its gates. With 3000 shots each
number above is uncertain by a few hundredths.

## Going further

- Raise the CZ fidelity to 0.995 and compare the curve.
- Fit an exponential to XEB against depth and read off the error per
  layer.
- Try more qubits. Each extra qubit doubles the memory the ideal
  probabilities take, which is why the largest experiments are hard to
  check on classical computers.
