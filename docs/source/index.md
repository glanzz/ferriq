---
myst:
  html_meta:
    description: "Ferriq is an exact state-vector quantum simulator written in Rust, with Python bindings. Its results are checked against Qiskit, qsim and qulacs, and it is faster than Qiskit Aer on 19 of 20 benchmarked workloads."
    keywords: "quantum computing, quantum simulator, Rust, Python, VQE, QAOA, quantum circuits, Ferriq"
---

# Ferriq

```{raw} html
<div class="ferriq-hero">
  <h1>A quantum simulator in Rust</h1>
  <p class="ferriq-tagline">
    Ferriq simulates quantum circuits exactly, with Python bindings and
    qubit checks at compile time. Its results are checked against Qiskit,
    qsim and qulacs. It is faster than Qiskit Aer on 19 of 20 benchmarked
    workloads, and faster than qulacs on all 12 that qulacs covers.
  </p>
  <div class="ferriq-buttons">
    <a class="ferriq-btn ferriq-btn-primary" href="getting-started/quickstart-rust.html">Get started&nbsp;→</a>
    <a class="ferriq-btn ferriq-btn-secondary" href="https://github.com/glanzz/simq">View on GitHub</a>
  </div>
</div>
```

::::{tab-set}

:::{tab-item} Rust
```rust
use ferriq::QuantumCircuit;

fn main() {
    // 3-qubit GHZ state
    let mut qc = QuantumCircuit::new(3);
    qc.h(0).cnot(0, 1).cnot(1, 2);

    let result = qc.simulate_with_shots(1024).unwrap();
    println!("{:?}", result.measurements.unwrap().sorted());
    // [("000", 517), ("111", 507)]
}
```
:::

:::{tab-item} Python
```python
import ferriq

builder = ferriq.CircuitBuilder(2)
builder.h(0)
builder.cx(0, 1)
circuit = builder.build()

simulator = ferriq.Simulator(ferriq.SimulatorConfig(shots=1024))
result = simulator.run(circuit)
print(result.state_vector)
```
:::

::::

## Benchmarks

Before any timing counts, the suite checks Ferriq's output against Qiskit (to
1e-12), qsim (to 5e-6) and qulacs (to 1e-12) on the same circuits.
[BENCHMARKS.md](https://github.com/glanzz/simq/blob/main/BENCHMARKS.md) has
the method, all 20 workloads and the one workload Ferriq loses.
`./benchmarks/run.sh` reproduces it.

```{raw} html
<div class="ferriq-chart-wrap">
  <img class="only-light ferriq-chart-img" src="_static/benchmarks/results-light.svg"
       alt="Ferriq, Qiskit, qsim and qulacs: median time per full evaluation, log scale.">
  <img class="only-dark ferriq-chart-img" src="_static/benchmarks/results-dark.svg"
       alt="Ferriq, Qiskit, qsim and qulacs: median time per full evaluation, log scale.">
</div>
```
<p class="ferriq-chart-hint">Scroll to see the full chart &rarr;</p>

*4 to 16 qubits, VQE, QAOA and GHZ sampling. In the full suite Ferriq is
faster than Qiskit Aer on 19 of 20 workloads (1.5x to 72.6x) and faster than
Qiskit's exact Statevector on all 20 (2.7x to 2534x). The closest competitor
was [qulacs](https://github.com/qulacs/qulacs), which Ferriq beats on every
covered workload by 1.0x to 1.9x.*

```{raw} html
<div class="ferriq-chart-wrap">
  <img class="only-light ferriq-chart-img--wide" src="_static/benchmarks/results-scaling-light.svg"
       alt="Ferriq, Aer and qulacs from 20 to 30 qubits, log scale. At 30 qubits the state does not fit in memory, shown as a dashed marker.">
  <img class="only-dark ferriq-chart-img--wide" src="_static/benchmarks/results-scaling-dark.svg"
       alt="Ferriq, Aer and qulacs from 20 to 30 qubits, log scale. At 30 qubits the state does not fit in memory, shown as a dashed marker.">
</div>
```
<p class="ferriq-chart-hint">Scroll to see the full chart &rarr;</p>

*Same machine, 20 to 30 qubits. Ferriq is still fastest at 28 qubits (a
4 GiB state). At 30 qubits a dense state vector needs 16 GiB and the machine
has 15 GiB, so every simulator stops there. Ferriq returns an error instead
of aborting.*

Ferriq loses one workload in the suite: a deep QFT at 16 qubits. Its gates
act on qubits far apart, and Ferriq's fusion pass only combines nearby gates.
BENCHMARKS.md explains the loss along with the wins.

## What you get

::::{grid} 1 2 2 3
:gutter: 3

:::{grid-item-card} Checked speed
Faster than Qiskit Aer on 19 of 20 benchmarked workloads, and faster than
qulacs on all 12 it covers. The numbers are above.
:::

:::{grid-item-card} Qubit checks at compile time
With the const-generic `CircuitBuilder<N>`, using a qubit the circuit
doesn't have is caught where you write it.
:::

:::{grid-item-card} A memory limit from the machine
The state switches between sparse and dense storage. `Simulator::run` sets
its qubit cap from the memory available and returns an error for a circuit
that won't fit. On 15 GiB of RAM the cap is 29 qubits.
:::

:::{grid-item-card} Variational algorithms
Exact expectation values, gradients, VQE and QAOA helpers, and built-in
optimizers.
:::

:::{grid-item-card} OpenQASM 2 import
Reads circuits from Qiskit, QASMBench and MQT Bench, with the full
`qelib1.inc` gate set.
:::

:::{grid-item-card} Python bindings
A Python API on top of the same Rust core.
:::

::::

Hardware backends (IBM Quantum through Qiskit Runtime), the transpiler and
routing are experimental and sit behind the `experimental-backend` feature.

## Explore the documentation

::::{grid} 1 2 2 2
:gutter: 3

:::{grid-item-card} Getting started
:link: getting-started/installation
:link-type: doc
Install Ferriq and run a first circuit in Rust or Python.
:::

:::{grid-item-card} User guide
:link: guide/circuits
:link-type: doc
Circuits, simulation, observables, VQE/QAOA, the compiler, noise models,
and hardware backends.
:::

:::{grid-item-card} Examples
:link: examples/index
:link-type: doc
Runnable examples, including Bell states, teleportation, VQE for the H₂
ground state and QAOA for MaxCut.
:::

:::{grid-item-card} Architecture
:link: architecture/index
:link-type: doc
How the eight workspace crates fit together.
:::

:::{grid-item-card} Contributing
:link: contributing/index
:link-type: doc
Development setup, coding standards, testing and the pull request workflow.
:::

:::{grid-item-card} API reference
:link: api/rust
:link-type: doc
Rust API docs (rustdoc) and the Python binding reference.
:::

::::

```{toctree}
:hidden:
:caption: Getting started

getting-started/installation
getting-started/quickstart-rust
getting-started/quickstart-python
```

```{toctree}
:hidden:
:caption: User guide

guide/circuits
guide/simulation
guide/observables-vqe
guide/qiskit
guide/gates-caching
guide/comparison
guide/compiler
guide/noise
guide/backends
```

```{toctree}
:hidden:
:caption: Examples

examples/index
```

```{toctree}
:hidden:
:caption: Reference

api/rust
api/python
```

```{toctree}
:hidden:
:caption: Development

architecture/index
contributing/index
contributing/testing
contributing/documentation
```
