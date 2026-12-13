# Benchmarks

The cross-validated comparison of Ferriq against Qiskit (exact Statevector
and Aer), qsim and qulacs lives in its own repository:
**[ferriq-benchmarks](https://github.com/glanzz/ferriq-benchmarks)**. It pins the Ferriq commit and every
simulator's version for each published result, and its `run.sh` reproduces
the numbers and charts in this repository's README.

Before any timing is shown, the harness checks that every simulator computes
the same answers on the same circuits (to 1e-12 against Qiskit and qulacs,
and 5e-6 against single-precision qsim). Headline: Ferriq is faster than
Qiskit Aer on 19 of 20 workloads at 4 to 16 qubits and loses one, a deep
16-qubit QFT, for reasons that repository explains.

## Micro-benchmarks in this repository

Each crate keeps Criterion micro-benchmarks in its `benches/` folder. They
catch speed regressions in the simulator itself and need nothing but Rust:

```bash
cargo bench --workspace --exclude ferriq-py
```
