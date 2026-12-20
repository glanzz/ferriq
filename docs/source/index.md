---
myst:
  html_meta:
    description: "Ferriq is an exact state-vector quantum simulator written in Rust, with Python bindings. It is built for variational algorithms such as VQE and QAOA, and can stand in for Qiskit's statevector primitives."
    keywords: "quantum computing, quantum simulator, Rust, Python, VQE, QAOA, quantum circuits, Ferriq"
---

# Ferriq

```{raw} html
<div class="ferriq-hero">
  <h1>A quantum simulator in Rust</h1>
  <p class="ferriq-tagline">
    Ferriq simulates quantum circuits exactly, with Python bindings and
    qubit checks at compile time. It is built for variational algorithms
    such as VQE and QAOA.
  </p>
  <div class="ferriq-buttons">
    <a class="ferriq-btn ferriq-btn-primary" href="getting-started/quickstart-rust.html">Get started&nbsp;→</a>
    <a class="ferriq-btn ferriq-btn-secondary" href="https://github.com/glanzz/ferriq">View on GitHub</a>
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

## What you get

::::{grid} 1 2 2 3
:gutter: 3

:::{grid-item-card} Works with Qiskit
Drop-in versions of Qiskit's V2 Sampler and Estimator primitives, so
existing Qiskit code can run on Ferriq by changing one class.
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

:::{grid-item-card} Tutorials
:link: tutorials/index
:link-type: doc
Error correction, spin-chain dynamics, error mitigation and random circuit
sampling, each as one page of Python.
:::

:::{grid-item-card} Examples
:link: examples/index
:link-type: doc
Runnable examples, including Bell states, teleportation, VQE for the H₂
ground state and QAOA for MaxCut.
:::

:::{grid-item-card} AI agents
:link: agents/index
:link-type: doc
Give AI agents Ferriq's simulator through ferriq-mcp, so they check their
circuits and answer with computed numbers.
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
guide/compiler
guide/noise
guide/backends
```

```{toctree}
:hidden:
:caption: Tutorials

tutorials/index
```

```{toctree}
:hidden:
:caption: Examples

examples/index
```

```{toctree}
:hidden:
:caption: AI agents

agents/index
agents/grounding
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
