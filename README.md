# Ferriq

[![Coverage Status](https://coveralls.io/repos/github/glanzz/simq/badge.svg?branch=main)](https://coveralls.io/github/glanzz/simq?branch=main)
[![Crates.io](https://img.shields.io/crates/v/ferriq.svg)](https://crates.io/crates/ferriq)
[![Documentation](https://docs.rs/ferriq/badge.svg)](https://docs.rs/ferriq)
[![Docs Site](https://github.com/glanzz/simq/actions/workflows/docs.yml/badge.svg)](https://glanzz.github.io/simq/)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE)

Ferriq (formerly SimQ) is an exact state-vector quantum simulator written in Rust, with Python bindings. It is built for variational algorithms such as VQE and QAOA.

## What Ferriq covers

The stable core:

- Exact state-vector simulation, with hybrid sparse and dense storage, SIMD kernels and gate fusion
- The standard gate set, parameterized circuits, measurement and sampling
- Expectation values of Pauli observables, and gradients
- Noise through Kraus channels
- Python bindings for all of the above

The `experimental-backend` feature adds hardware backends (IBM Quantum through Qiskit Runtime), the transpiler, SABRE routing, gate decomposition and hardware-aware compilation. These are off by default and have no stability promise. Other providers and GPU execution are not implemented.

## Benchmarks

Before any timing counts, the suite checks Ferriq's output against Qiskit (to 1e-12), qsim (to 5e-6) and qulacs (to 1e-12) on the same circuits. [BENCHMARKS.md](BENCHMARKS.md) has the method, all 20 workloads and the one workload Ferriq loses. `./benchmarks/run.sh` reproduces it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmarks/results-dark.svg">
  <img alt="Ferriq, Qiskit, qsim and qulacs: median time per full energy evaluation or 1024-shot sampling run, log scale. Ferriq is fastest on 10 of these 12 workloads; qsim is faster for 16-qubit VQE and QAOA (see BENCHMARKS.md)." src="benchmarks/results-light.svg">
</picture>

*4 to 16 qubits, VQE, QAOA and GHZ sampling. In the full suite Ferriq is faster than Qiskit Aer on 19 of 20 workloads (1.5x to 72.6x) and faster than Qiskit's exact Statevector on all 20 (2.7x to 2534x). The closest competitor was [qulacs](https://github.com/qulacs/qulacs), which Ferriq beats on every covered workload by 1.0x to 1.9x.*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmarks/results-scaling-dark.svg">
  <img alt="Ferriq, Aer and qulacs from 20 to 30 qubits, log scale. Ferriq is fastest through 28 qubits. All three stop at 30 qubits (a 16 GiB state on a 15 GiB machine), shown as a dashed marker instead of a bar." src="benchmarks/results-scaling-light.svg">
</picture>

*Same machine, 20 to 30 qubits. Ferriq is still fastest at 28 qubits (a 4 GiB state). At 30 qubits a dense state vector needs 16 GiB and the machine has 15 GiB, so every simulator stops there. Ferriq returns an error instead of aborting.*

Ferriq loses one workload in the suite: a deep QFT at 16 qubits. Its gates act on qubits far apart, and Ferriq's fusion pass only combines nearby gates. BENCHMARKS.md explains the loss along with the wins.

## Quick start

```toml
[dependencies]
ferriq = "0.1"
```

To follow `main` instead, use `ferriq = { git = "https://github.com/glanzz/simq" }`. The Python bindings are not on PyPI yet. Build them with maturin as described in [Installation](https://glanzz.github.io/simq/getting-started/installation.html).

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

Gate methods chain and never panic. The first invalid operation, such as an
out-of-range qubit, is recorded and returned as an error from `build()` or
`simulate()`. The gates are `h`, `x`, `y`, `z`, `s`, `t`, `sx` (and their
daggers), `rx`, `ry`, `rz`, `p`, `u1`/`u2`/`u3`, `cnot`/`cx`, `cy`, `cz`,
`cp`, `swap`, `iswap`, `ecr`, `rxx`/`ryy`/`rzz`, `toffoli`/`ccx` and
`cswap`. Use `gate(...)` for a custom gate.

The lower-level crates come with the same dependency:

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

An exact expectation value is one call, so a VQE energy function is a few lines:

```rust
use ferriq::{PauliObservable, PauliString, QuantumCircuit};

let hamiltonian = PauliObservable::from_pauli_string(
    PauliString::from_str("Z").unwrap(), 1.0);

let energy = |theta: f64| {
    let mut qc = QuantumCircuit::new(1);
    qc.ry(theta, 0);
    qc.expectation_value(&hamiltonian).unwrap()
};
// energy(θ) = cos(θ); minimize it with any optimizer
```

`cargo run -p ferriq --example vqe_fluent` runs a full gradient-descent VQE
loop. `ferriq-sim/examples/` has longer workflows with the built-in
optimizers and gradient methods, such as `vqe_h2_molecule` and `qaoa_maxcut`.

### From Qiskit

The Python package has drop-in versions of Qiskit's V2 primitives. Code
that uses `StatevectorSampler` or `StatevectorEstimator` switches to Ferriq
by changing the class it creates:

```python
from qiskit import QuantumCircuit
from qiskit.quantum_info import SparsePauliOp
from ferriq.qiskit import FerriqEstimator, FerriqSampler

qc = QuantumCircuit(2)
qc.h(0)
qc.cx(0, 1)

evs = FerriqEstimator().run([(qc, SparsePauliOp("ZZ"))]).result()[0].data.evs

qc.measure_all()
counts = FerriqSampler(seed=7).run([qc], shots=1000).result()[0].data.meas.get_counts()
```

This needs Qiskit 1.2 or later (`pip install "ferriq[qiskit]"` once the
wheels are on PyPI). Parameter sweeps and observable arrays work as they do
in Qiskit. Measurements must come at the end of the circuit; mid-circuit
measurement, reset and classical control flow raise an error. The
[Qiskit guide](https://glanzz.github.io/simq/guide/qiskit.html) has the
details and timings against Qiskit's own primitives and Aer.

## Features

- Speed you can check. Every benchmark number above comes from `./benchmarks/run.sh`.
- Qubit indices checked at compile time. With the const-generic `CircuitBuilder<N>`, an out-of-range qubit is an error at the call site:
  ```rust
  let mut builder = ferriq::prelude::CircuitBuilder::<4>::new();
  builder.qubit(5).unwrap_err(); // a 4-qubit builder has no qubit 5
  ```
- A memory limit taken from the machine. The state switches between sparse and dense storage, and `Simulator::run` sets its qubit cap from the memory available (`16 x 2^n` bytes per state). A circuit that is too large gets an error instead of an abort. On 15 GiB of RAM the cap is 29 qubits (see BENCHMARKS.md).
- Gradients for variational algorithms such as VQE and QAOA.
- Gate matrices cached at compile time. Common rotation angles take 0 to 5 ns to look up instead of computing a matrix. A cache hit needs an exact match to 1e-12, so results are never approximated. [`ferriq-gates/COMPILE_TIME_CACHING.md`](ferriq-gates/COMPILE_TIME_CACHING.md) has the design.
- OpenQASM 2 import. `ferriq::qasm::parse_qasm2` reads circuits from Qiskit, QASMBench or MQT Bench, with the full `qelib1.inc` gate set. A file that uses something Ferriq can't simulate yet (`reset`, `if`, mid-circuit measurement) gets an error with the line number. Ferriq never runs a different circuit in its place.

## Architecture

| Crate | Contents |
|-------|----------|
| `ferriq` | The `QuantumCircuit` builder, plus re-exports of the crates below |
| `ferriq-core` | Core types and traits |
| `ferriq-state` | Sparse and dense state vectors |
| `ferriq-gates` | Gate library, SIMD kernels and compile-time caching |
| `ferriq-macros` | Procedural macros that generate gate matrices at compile time |
| `ferriq-compiler` | Optimization passes such as gate fusion (decomposition and hardware-aware compilation are experimental) |
| `ferriq-sim` | The simulator |
| `ferriq-backend` | Experimental hardware backends, transpiler and routing |

## Documentation

The documentation site is [glanzz.github.io/simq](https://glanzz.github.io/simq/):

| Section | What's there |
|---------|--------------|
| [Installation](https://glanzz.github.io/simq/getting-started/installation.html) | Rust crate setup and Python bindings via maturin |
| [Quickstart (Rust)](https://glanzz.github.io/simq/getting-started/quickstart-rust.html) | A first circuit, simulated |
| [Quickstart (Python)](https://glanzz.github.io/simq/getting-started/quickstart-python.html) | The same in Python |
| [User guide](https://glanzz.github.io/simq/guide/circuits.html) | Circuits, simulation, VQE/QAOA, using Ferriq from Qiskit, compiler, noise, experimental backends |
| [Examples](https://glanzz.github.io/simq/examples/) | A list of every runnable example in the workspace |
| [Architecture](https://glanzz.github.io/simq/architecture/) | How the eight crates fit together |
| [Contributing](https://glanzz.github.io/simq/contributing/) | Dev setup, testing, and the PR workflow |

The Rust API reference is on [docs.rs/ferriq](https://docs.rs/ferriq). To build it locally, run `cargo doc --workspace --exclude ferriq-py --no-deps --open`.

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md). The [contributing guide](https://glanzz.github.io/simq/contributing/) covers coding standards and the pull request workflow. Issues labelled [good first issue](https://github.com/glanzz/simq/labels/good%20first%20issue) are a good place to begin. Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

### Development setup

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

# Re-run the checked comparison with Qiskit, qsim and qulacs (see BENCHMARKS.md)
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

Ferriq draws on [Qiskit](https://qiskit.org/), [Cirq](https://quantumai.google/cirq), [Q#](https://azure.microsoft.com/en-us/products/quantum/) and [QuEST](https://quest.qtechtheory.org/).

## Citation

To cite Ferriq in research, use the metadata in [CITATION.cff](CITATION.cff).
GitHub's "Cite this repository" button turns it into APA or BibTeX.
