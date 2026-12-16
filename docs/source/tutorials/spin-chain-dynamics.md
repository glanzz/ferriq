---
myst:
  html_meta:
    description: "Hamiltonian simulation tutorial in Python with Ferriq: Trotterized time evolution of a transverse-field Ising spin chain, checked against exact diagonalization."
---

# Spin-chain dynamics

Simulating how a quantum system changes over time is one of the first
uses expected of quantum computers, and recent hardware results have run
spin chains with dozens of sites. This tutorial does the same on four
qubits: it evolves a transverse-field Ising chain with a Trotterized
circuit and checks the result against the exact answer from NumPy.

The Hamiltonian is

H = −J Σ Zᵢ Zᵢ₊₁ − h Σ Xᵢ

with J = h = 1. The chain starts with every spin up, |0000⟩, and you
follow the average magnetization ⟨Z⟩ as time goes on.

## Trotter steps

The two parts of H don't commute, so the circuit applies them in turn,
over many short time steps of length dt. Each step is
exp(i J dt Zᵢ Zᵢ₊₁) on every neighbouring pair, then exp(i h dt Xᵢ) on every
qubit. In Ferriq, `rz(q, θ)` is exp(−iθZ/2) and `rx(q, θ)` is
exp(−iθX/2), and a ZZ rotation is an `rz` between two CNOTs.

```python
import numpy as np
from ferriq import CircuitBuilder, Simulator

n, J, h = 4, 1.0, 1.0


def trotter_circuit(t, steps):
    dt = t / steps
    b = CircuitBuilder(n)
    for _ in range(steps):
        # exp(i J dt Z_i Z_{i+1}) for each neighbouring pair
        for i in range(n - 1):
            b.cx(i, i + 1)
            b.rz(i + 1, -2 * J * dt)
            b.cx(i, i + 1)
        # exp(i h dt X_i) on every qubit
        for i in range(n):
            b.rx(i, -2 * h * dt)
    return b.build()


def magnetization(probabilities):
    # Average <Z> over all qubits; qubit q is bit q of the basis index
    m = 0.0
    for index, p in enumerate(probabilities):
        ones = bin(index).count("1")
        m += p * (n - 2 * ones) / n
    return m


sim = Simulator()
for t in [0.0, 0.5, 1.0, 1.5, 2.0]:
    probs = sim.run(trotter_circuit(t, steps=20)).probabilities
    print(f"t = {t:.1f}   magnetization {magnetization(probs):+.3f}")
```

```text
t = 0.0   magnetization +1.000
t = 0.5   magnetization +0.617
t = 1.0   magnetization +0.135
t = 1.5   magnetization -0.037
t = 2.0   magnetization +0.019
```

The transverse field tips the spins away from up, and the magnetization
falls from 1 toward zero. `sim.run` returns the exact state, so these
numbers carry no sampling noise.

## Checking against the exact answer

Four qubits make a 16 by 16 Hamiltonian, small enough to diagonalize
directly. The basis order has to match Ferriq's, where qubit 0 is the
lowest bit of the index, so qubit 0 is the last factor in each Kronecker
product.

```python
I = np.eye(2)
X = np.array([[0, 1], [1, 0]])
Z = np.diag([1.0, -1.0])


def on(op, q):
    mats = [op if k == q else I for k in reversed(range(n))]
    out = mats[0]
    for m in mats[1:]:
        out = np.kron(out, m)
    return out


H = -J * sum(on(Z, i) @ on(Z, i + 1) for i in range(n - 1)) - h * sum(on(X, i) for i in range(n))
energies, vectors = np.linalg.eigh(H)


def exact_magnetization(t):
    psi0 = np.zeros(2**n)
    psi0[0] = 1.0
    psi = vectors @ (np.exp(-1j * energies * t) * (vectors.conj().T @ psi0))
    return magnetization(np.abs(psi) ** 2)


t = 2.0
print(f"exact at t = {t}: {exact_magnetization(t):+.4f}")
for steps in [2, 5, 10, 20, 50]:
    m = magnetization(sim.run(trotter_circuit(t, steps)).probabilities)
    print(f"{steps:3d} steps: {m:+.4f}   error {abs(m - exact_magnetization(t)):.4f}")
```

```text
exact at t = 2.0: +0.0190
  2 steps: +0.3328   error 0.3138
  5 steps: +0.0221   error 0.0031
 10 steps: +0.0198   error 0.0008
 20 steps: +0.0192   error 0.0002
 50 steps: +0.0190   error 0.0000
```

The Trotter error shrinks as the steps get shorter. On hardware each step
adds gates and therefore noise, so picking the number of steps is a trade
between the two kinds of error.

## Going further

- Start from a different state, for example with an `x` on one end of the
  chain, and watch the flipped spin spread.
- Use a second-order step: half the X rotation, the full ZZ layer, then
  the other half.
- Add a `HardwareNoiseModel` and find the number of steps that gives the
  smallest total error.
