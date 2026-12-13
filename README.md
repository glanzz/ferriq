# Ferriq - High-Performance Quantum Computing SDK

[![Coverage Status](https://coveralls.io/repos/github/glanzz/simq/badge.svg?branch=main)](https://coveralls.io/github/glanzz/simq?branch=main)
[![Crates.io](https://img.shields.io/crates/v/ferriq.svg)](https://crates.io/crates/ferriq)
[![Documentation](https://docs.rs/ferriq/badge.svg)](https://docs.rs/ferriq)
[![Docs Site](https://github.com/glanzz/simq/actions/workflows/docs.yml/badge.svg)](https://glanzz.github.io/simq/)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE)

Ferriq (formerly SimQ) is a quantum computing SDK in Rust, built for speed without giving up type safety or an ergonomic API.

## What Ferriq is for

Ferriq is a fast, exact state-vector simulator for variational quantum
algorithms such as VQE and QAOA, written in Rust with Python bindings. The
stable core is:

- Exact state-vector simulation (hybrid sparse/dense storage, SIMD kernels, gate fusion)
- The standard gate set, parameterized circuits, measurement and sampling
- Expectation values of Pauli observables and gradients
- Noise through Kraus channels
- Python bindings for all of the above

**Experimental**, off by default and outside any stability promise: hardware
backends (IBM Quantum through Qiskit Runtime), the transpiler, SABRE routing,
gate decomposition and hardware-aware compilation. Enable them with the
`experimental-backend` feature. Other providers and GPU execution are not
implemented.

## Benchmarks

Every number below comes from a cross-validated suite: Ferriq's output is checked against Qiskit (to 1e-12), qsim (to 5e-6), and qulacs (to 1e-12) on identical circuits before any timing is trusted. Full methodology, all 20 workloads, and the one documented loss are in [BENCHMARKS.md](BENCHMARKS.md); `./benchmarks/run.sh` reproduces it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmarks/results-dark.svg">
  <img alt="Ferriq vs Qiskit vs qsim vs qulacs benchmark results: median time per full energy evaluation / 1024-shot sampling run, log scale. Ferriq leads on 10 of these 12 workloads; qsim is faster for 16-qubit VQE and QAOA (see BENCHMARKS.md)." src="benchmarks/results-dark.svg">
</picture>

*4-16 qubits, VQE / QAOA / GHZ sampling. Ferriq beats Qiskit Aer on 19 of 20 workloads in the full suite (1.5-72.6x) and exact Statevector on all 20 (2.7-2534x). The strongest competitor found is [qulacs](https://github.com/qulacs/qulacs); Ferriq still leads it on every covered workload, by 1.0-1.9x.*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmarks/results-scaling-dark.svg">
  <img alt="Ferriq vs Aer vs qulacs scaling from 20 to 30 qubits, log scale. Ferriq leads through 28 qubits; all three simulators hit a hard wall at 30 qubits (16 GiB state vs. 15 GiB RAM), shown as a dashed 'rejected / not attempted' marker rather than a bar." src="benchmarks/results-scaling-light.svg">
</picture>

*Same machine, pushed to the edge: 20-30 qubits. Ferriq still leads at 28 qubits (4 GiB state), and every simulator hits the same wall at 30: a dense statevector needs 16 GiB, more than the 15 GiB box has. That's physics, not a bug: Ferriq fails cleanly with a clear error instead of aborting.*

This isn't cherry-picked. The suite also loses one workload (deep QFT at 16 qubits, where the gate structure is long-range and Ferriq's fusion pass is local), and BENCHMARKS.md documents that loss and why it happens, not just the wins.

## Quick Start

```toml
[dependencies]
ferriq = { git = "https://github.com/glanzz/simq" }
```

> **Note:** Ferriq is not on crates.io or PyPI yet. Until the first
> registry release, depend on the Git repository as shown above, and build
> the Python bindings with maturin (see
> [Installation](https://glanzz.github.io/simq/getting-started/installation.html)).

```rust
use ferriq::QuantumCircuit;

fn main() {
    // Create a 3-qubit GHZ circuit
    let mut qc = QuantumCircuit::new(3);
    qc.h(0)          // Hadamard on qubit 0
        .cnot(0, 1)  // CNOT: control=0, target=1
        .cnot(1, 2); // CNOT: control=1, target=2

    // Simulate with 1024 measurement shots
    let result = qc.simulate_with_shots(1024).unwrap();
    let counts = result.measurements.unwrap();
    println!("Results: {:?}", counts.sorted());
    // e.g. [("000", 517), ("111", 507)]
}
```

Gate methods chain fluently and never panic: the first invalid operation
(e.g. an out-of-range qubit) is recorded and returned as an error from
`build()` or `simulate()`. The full standard gate set is available:
`h`, `x`, `y`, `z`, `s`, `t`, `sx` (and daggers), `rx`, `ry`, `rz`, `p`,
`u1`/`u2`/`u3`, `cnot`/`cx`, `cy`, `cz`, `cp`, `swap`, `iswap`, `ecr`,
`rxx`/`ryy`/`rzz`, `toffoli`/`ccx`, `cswap`, plus a `gate(...)` escape
hatch for custom gates.

For lower-level control, the subcrate APIs are available through the same dependency:

```rust
use ferriq::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(2);
    circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)])?;
    circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)])?;

    let result = Simulator::new(SimulatorConfig::default()).run(&circuit)?;
    println!("Final state has {} qubits", result.num_qubits());
    Ok(())
}
```

VQE energy functions are a few lines, since exact expectation values are one call away:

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

Run `cargo run -p ferriq --example vqe_fluent` for a complete gradient-descent
VQE loop, and see `ferriq-sim/examples/` for full workflows with the built-in
optimizers and gradient methods (`vqe_h2_molecule`, `qaoa_maxcut`, ...).

## Why Ferriq

- **Measured, not claimed, performance**: see Benchmarks above; every number is reproducible with `./benchmarks/run.sh`.
- **Type-safe by construction**: the const-generic `CircuitBuilder<N>` catches an out-of-range qubit at the call site, not at runtime:
  ```rust
  let mut builder = ferriq::prelude::CircuitBuilder::<4>::new();
  builder.qubit(5).unwrap_err(); // qubit 5 doesn't exist, caught immediately
  ```
- **Memory-aware, not just memory-efficient**: a hybrid sparse/dense state representation, and `Simulator::run` derives its qubit cap from actual available memory (`16 x 2^n` bytes per state), refusing an oversized circuit cleanly instead of aborting. Measured cap: 29 qubits on 15 GiB of RAM (see BENCHMARKS.md).
- **Built-in gradients**: automatic gradient computation for VQE/QAOA-style variational algorithms.
- **Compile-time gate matrix caching**: common rotation angles resolve in 0-5ns instead of computing a matrix at runtime; see [`ferriq-gates/COMPILE_TIME_CACHING.md`](ferriq-gates/COMPILE_TIME_CACHING.md) for the full design and its accuracy guarantee (cache hits are exact-match only, to 1e-12; never approximated).
- **Reads OpenQASM 2**: `ferriq::qasm::parse_qasm2` loads circuits written by Qiskit, QASMBench or MQT Bench, with the full `qelib1.inc` gate set. Anything it can't simulate yet (`reset`, `if`, mid-circuit measurement) is a clear error with the line number, never a silently different circuit.

## Architecture

- **ferriq**: Umbrella crate, the fluent `QuantumCircuit` builder plus re-exports of everything below
- **ferriq-core**: Core types and traits
- **ferriq-state**: Quantum state representations (sparse/dense)
- **ferriq-gates**: Gate library with SIMD optimizations and compile-time caching
- **ferriq-macros**: Procedural macros for compile-time code generation
- **ferriq-compiler**: Circuit optimization passes such as gate fusion (decomposition and hardware-aware compilation are experimental)
- **ferriq-sim**: High-performance simulator
- **ferriq-backend**: Experimental: hardware backends, transpiler and routing

## Documentation

The full documentation lives at **[glanzz.github.io/simq](https://glanzz.github.io/simq/)**:

| Section | What's there |
|---------|--------------|
| [Installation](https://glanzz.github.io/simq/getting-started/installation.html) | Rust crate setup and Python bindings via maturin |
| [Quickstart (Rust)](https://glanzz.github.io/simq/getting-started/quickstart-rust.html) | Your first circuit in five minutes |
| [Quickstart (Python)](https://glanzz.github.io/simq/getting-started/quickstart-python.html) | The Python API tour |
| [User guide](https://glanzz.github.io/simq/guide/circuits.html) | Circuits, simulation, VQE/QAOA, compiler, noise, experimental backends |
| [Examples](https://glanzz.github.io/simq/examples/) | Every runnable example in the workspace, catalogued |
| [Architecture](https://glanzz.github.io/simq/architecture/) | How the eight crates fit together |
| [Contributing](https://glanzz.github.io/simq/contributing/) | Dev setup, testing, and the PR workflow |

Rust API reference: [docs.rs/ferriq](https://docs.rs/ferriq) (or `cargo doc --workspace --exclude ferriq-py --no-deps --open` locally).

## Contributing

We welcome contributions! Start with [CONTRIBUTING.md](CONTRIBUTING.md), then the full [contributing guide](https://glanzz.github.io/simq/contributing/) for coding standards and the PR workflow. Issues labelled [good first issue](https://github.com/glanzz/simq/labels/good%20first%20issue) are a good place to begin. Please follow our [Code of Conduct](CODE_OF_CONDUCT.md).

### Development Setup

```bash
# Clone the repository
git clone https://github.com/glanzz/simq.git
cd simq

# Build the project (ferriq-py is built separately with maturin)
cargo build --workspace --exclude ferriq-py

# Run tests
cargo test --workspace --exclude ferriq-py

# Run benchmarks
cargo bench

# Reproduce the full cross-validated Ferriq vs Qiskit/qsim/qulacs comparison (see BENCHMARKS.md)
./benchmarks/run.sh

# Format code
cargo fmt

# Run linter
cargo clippy

# Build the documentation site (output in docs/build/html)
pip install -r docs/requirements.txt
make -C docs html
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Acknowledgments

Ferriq is inspired by:

- [Qiskit](https://qiskit.org/) - Python quantum computing framework
- [Cirq](https://quantumai.google/cirq) - Google's quantum framework
- [Q#](https://azure.microsoft.com/en-us/products/quantum/) - Microsoft's quantum language
- [QuEST](https://quest.qtechtheory.org/) - Quantum Exact Simulation Toolkit

## Citation

If you use Ferriq in your research, please cite it using the metadata in
[CITATION.cff](CITATION.cff) (GitHub's "Cite this repository" button gives
APA and BibTeX).
