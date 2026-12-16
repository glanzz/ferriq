---
myst:
  html_meta:
    description: "Variational algorithms with Ferriq: Pauli observables, exact expectation values, gradients, built-in optimizers, and VQE/QAOA helpers."
---

# Observables, VQE and QAOA

Ferriq is built for variational algorithms. An exact expectation value is
one call, gradients are built in, and `ferriq-sim` includes classical
optimizers and VQE and QAOA circuit helpers.

## Pauli observables

Hamiltonians are sums of weighted Pauli strings:

```rust
use ferriq::{PauliObservable, PauliString};

// H = 1.0 * Z
let h = PauliObservable::from_pauli_string(
    PauliString::from_str("Z").unwrap(), 1.0);

// Multi-qubit strings work the same way: "XXZI", "ZZII", ...
let zz = PauliObservable::from_pauli_string(
    PauliString::from_str("ZZ").unwrap(), 0.5);
```

## Exact expectation values

An energy function for VQE is a few lines:

```rust
use ferriq::{PauliObservable, PauliString, QuantumCircuit};

let hamiltonian = PauliObservable::from_pauli_string(
    PauliString::from_str("Z").unwrap(), 1.0);

let energy = |theta: f64| {
    let mut qc = QuantumCircuit::new(1);
    qc.ry(theta, 0);
    qc.expectation_value(&hamiltonian).unwrap()
};
// energy(θ) = cos(θ); minimize with your favourite optimizer
```

## A complete VQE loop

The core of the loop is nothing more than the energy function above plus a
central finite-difference gradient:

```rust
let grad = (energy(theta + eps) - energy(theta - eps)) / (2.0 * eps);
theta -= learning_rate * grad;
```

Exact gate matrices make finite differences reliable at any angle. For a
runnable version of this exact loop — optimizing RY(θ)|0⟩ against H = Z,
converging to the ground state energy −1 at θ = π — see
[Minimal VQE with gradient descent](../examples/index.md#minimal-vqe-with-gradient-descent)
in the examples gallery.

## Gradient methods

The `ferriq_sim::gradient` module has several methods:

| Method | Module | Notes |
|--------|--------|-------|
| Finite differences | `finite_difference` | Simple, works with any circuit |
| Parameter shift | `parameter_shift` | Exact gradients for rotation gates |
| Forward-mode autodiff | `autodiff` (`Dual`) | Dual-number based |
| Reverse-mode autodiff | `autodiff` (`ReverseTape`, `HybridAD`) | Scales to many parameters |
| Batch evaluation | `batch`, `batch_advanced` | Parallel energy/gradient batches, grid search, importance sampling |

See
[Gradient computation with automatic fallback](../examples/variational.md#gradient-computation-with-automatic-fallback)
for a runnable example of falling back to another method when a gate has no
analytic rule.

## Classical optimizers

`ferriq_sim::gradient::classical_optimizers` includes L-BFGS
(`LBFGSOptimizer`) and Nelder-Mead (`NelderMeadOptimizer`), each with a
config struct. Convergence monitoring is in `gradient::convergence`
(`ConvergenceMonitor`, `StoppingCriterion`, `BestTracker`). See
[Convergence monitoring](../examples/variational.md#convergence-monitoring) and
[Comparing optimizers on a fixed VQE problem](../examples/variational.md#comparing-optimizers-on-a-fixed-vqe-problem)
for runnable examples.

## VQE and QAOA circuit helpers

`ferriq_sim` also has ansatz constructors:

- `vqe_hardware_efficient_ansatz(num_qubits, params)` builds the standard
  hardware-efficient layered ansatz.
- `qaoa_circuit(...)` builds a QAOA circuit from a problem Hamiltonian.

## End-to-end examples

Full code and captured output for all six variational examples — H2
molecule ground state (VQE), MaxCut (QAOA), QAOA across problems and graph
topologies, an optimizer comparison, convergence monitoring, and gradient
computation with automatic fallback — are on the
[variational algorithms page](../examples/variational.md).
