# Changelog

All notable changes to Ferriq are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Until 1.0, a minor version (0.x)
may change the public API.

## [Unreleased]

### Added

- The CCZ (controlled-controlled-Z) gate: `CCZ` in Rust, `CCZGate` and
  `CircuitBuilder.ccz` in Python, and `ccz` in OpenQASM programs that include
  `qelib1.inc`.

### Changed

- The `qiskit` extra now asks for `qiskit>=1.2,<3`, so a future Qiskit 3
  isn't installed until Ferriq has been tested against it.

## [0.2.0]

A Python release. The Rust crates have no code changes since 0.1.0.

### Added

- Python can read OpenQASM 2.0: `ferriq.parse_qasm(source)` returns the
  circuit with its registers and measurements, and `Circuit.from_qasm(source)`
  returns the circuit alone. Errors raise `ferriq.QasmError` with the line
  and column.
- Four Python tutorials in the docs: a repetition code, spin chain dynamics,
  error mitigation and random circuit sampling.

### Changed

- In Python, `Simulator.run_with_shots` on a circuit with no noise model
  now simulates the circuit once and draws every shot from the final
  state, instead of simulating it again for each shot.

### Fixed

- In Python, `SimulatorConfig(seed=...)` had no effect: sampling and noise
  drew from an unseeded generator. The seed now makes `run_with_shots` and
  noisy `run` give the same results every time.
- The noise model examples in the Python quickstart failed; the docs' Python
  code now runs in the test suite.

## [0.1.0]

The first release, on crates.io and PyPI.

### Added

- `QuantumCircuit`, a fluent circuit builder, and the const-generic
  `CircuitBuilder<N>`, which checks qubit indices at compile time.
- A state-vector simulator with a hybrid sparse and dense state, parallel gate
  application, and a qubit cap worked out from the memory actually available.
- Exact expectation values of Pauli observables, and shot sampling.
- Gradients for variational algorithms (parameter shift and finite
  differences), with VQE and QAOA helpers and built-in optimizers.
- Circuit optimization passes, including dead-code elimination, template
  matching and gate fusion, on by default.
- Compile-time caching of gate matrices for common rotation angles.
- An OpenQASM 2 importer (`ferriq::qasm::parse_qasm2`,
  `QuantumCircuit::from_qasm2`) with the full `qelib1.inc` gate set. It gives
  the same final states as Qiskit on every QASMBench small and medium circuit
  it reads, up to 22 qubits. It refuses files past fixed limits (65,536
  qubits, 4 million operations, 50 million gate expansions, expressions 64
  deep) so an untrusted file cannot exhaust memory or the stack.
- Noise models for density-matrix and trajectory simulation.
- Experimental hardware backends, transpiler and SABRE routing behind the
  `experimental-backend` feature.
- The `ferriq` Python package on PyPI: wheels for Linux and Windows on
  Python 3.9 and later, and a source distribution.

### Changed

- The Python bindings use PyO3 0.30, which fixes the two PyO3 security
  advisories RUSTSEC-2025-0020 and RUSTSEC-2026-0177. Building them from
  source needs Rust 1.85 or newer; the Rust crates build with Rust 1.75.

### Security

- The SIMD gate functions in `ferriq-state` and the simulator kernels check
  the state length and qubit indices before indexing. Before this, a wrong
  qubit count or a state length that is not a power of two led to reads and
  writes past the end of the state vector.
- The experimental IBM Quantum backend hides its token in `Debug` output,
  refuses a non-HTTPS API URL except for localhost, and checks backend names
  and job ids before putting them in a URL.

### Fixed

- `Circuit::from_bytes` and `Circuit::from_json` return an error for a
  circuit with 0 qubits instead of panicking.

- Gate fusion could put a fused block ahead of gates it depended on, giving
  wrong states on some circuits of 14 or more qubits with default settings.
- Layer-wise QAOA optimization reported `GradientConverged` when any one
  layer converged, even if a later layer ran out of iterations. It now
  reports `GradientConverged` only when every layer converged, and
  `MaxIterations` otherwise.
- The API docs build with no rustdoc warnings, and CI fails on new ones.

[Unreleased]: https://github.com/glanzz/ferriq/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/glanzz/ferriq/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/glanzz/ferriq/releases/tag/v0.1.0
