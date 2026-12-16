---
myst:
  html_meta:
    description: "Runnable Ferriq examples: Bell states, GHZ, quantum teleportation, VQE for the H2 molecule, QAOA MaxCut, compiler pipelines, and Python scripts."
---

# Examples

Every example below is in the repository and runs as is. Rust
examples run with `cargo run -p <crate> --example <name>`; Python examples
run with `python <script>` after building the bindings.

```{toctree}
:hidden:

circuits
states
variational
gates-compiler
```

## Start here

### Bell state / GHZ (Rust)

```rust
use ferriq::QuantumCircuit;

fn main() {
    let mut qc = QuantumCircuit::new(3);
    qc.h(0).cnot(0, 1).cnot(1, 2);

    let result = qc.simulate_with_shots(1024).unwrap();
    println!("{:?}", result.measurements.unwrap().sorted());
    // [("000", ~512), ("111", ~512)]
}
```

### Fluent API tour

```bash
cargo run -p ferriq --example fluent_api
```

Covers the whole builder surface: gates, inspection, ASCII rendering,
error handling, exact probabilities.

## Variational algorithms

### Minimal VQE with gradient descent

```bash
cargo run -p ferriq --example vqe_fluent
```

Optimizes the one-parameter ansatz RY(θ)|0⟩ against H = Z and converges to
energy −1 at θ = π. The whole loop:

```rust
use ferriq::{PauliObservable, PauliString, QuantumCircuit};

fn energy(theta: f64, hamiltonian: &PauliObservable) -> f64 {
    let mut qc = QuantumCircuit::new(1);
    qc.ry(theta, 0);
    qc.expectation_value(hamiltonian).expect("simulation failed")
}

fn main() {
    let hamiltonian = PauliObservable::from_pauli_string(
        PauliString::from_str("Z").unwrap(), 1.0);

    let (mut theta, lr, eps) = (0.5, 0.4, 1e-6);
    for _ in 0..40 {
        let grad = (energy(theta + eps, &hamiltonian)
                  - energy(theta - eps, &hamiltonian)) / (2.0 * eps);
        theta -= lr * grad;
    }
    println!("theta = {theta:.6}, energy = {:.8}", energy(theta, &hamiltonian));
}
```

### Full-scale VQE and QAOA

Full code and captured output for all six examples are on the
[variational algorithms page](variational.md): H2 molecule ground state,
MaxCut with QAOA, QAOA across graph topologies and problem types, an
optimizer comparison (gradient descent, adaptive VQE, momentum, Adam),
convergence monitoring, and gradient computation with automatic fallback.

## States, measurement, and observables

Full code and captured output for all eight examples are on the
[states and observables page](states.md): quantum teleportation, Pauli
observables, computational-basis measurement, sparse states, adaptive
sparse↔dense conversion, copy-on-write state branching, efficient
sampling, and state normalization validation.

## Circuit tooling

Full code and captured output for all seven examples are on the
[circuit tooling page](circuits.md): the const-generic circuit builder,
ASCII circuit rendering, Bloch sphere visualization, the circuit debugger,
circuit validation, circuit serialization, and parameter tracking.

## Gates and compiler

Full code and captured output for all 14 examples are on the
[gates and compiler page](gates-compiler.md): custom gate construction,
compile-time gate matrices, lookup tables for small-angle rotations,
diagonal gate optimization, the optimization pipeline and levels, gate
fusion, compilation caching, circuit analysis and resource estimation,
gate commutation rules, execution planning, gate decomposition, lazy gate
evaluation, adaptive/hardware-aware compilation, and template matching.

(See [the compiler guide](../guide/compiler.md) for more on the passes
themselves.)

## Python examples

Located in [`ferriq-py/examples/`](https://github.com/glanzz/ferriq/tree/main/ferriq-py/examples):

| Script | What it shows |
|--------|---------------|
| `00_getting_started.py` | End-to-end tour of the Python API |
| `basic_circuit.py` | Circuit construction and simulation |
| `parameterized_circuit.py` | Parameterized gates and sweeps |
| `noise_simulation.py` | Noise channels and hardware models |
| `vqe_example.py` | Complete VQE optimization loop |

```bash
cd ferriq-py
maturin develop --release
python examples/vqe_example.py
```
