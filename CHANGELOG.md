# Changelog

All notable changes to Ferriq are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Until 1.0, a minor version (0.x)
may change the public API.

## [Unreleased]

## [0.1.0]

The first release on crates.io.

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
  it reads, up to 22 qubits.
- Noise models for density-matrix and trajectory simulation.
- Experimental hardware backends, transpiler and SABRE routing behind the
  `experimental-backend` feature.

### Fixed

- Gate fusion could put a fused block ahead of gates it depended on, giving
  wrong states on some circuits of 14 or more qubits with default settings.

[Unreleased]: https://github.com/glanzz/simq/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/glanzz/simq/releases/tag/v0.1.0
