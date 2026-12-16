---
myst:
  html_meta:
    description: "Ferriq Python API reference: circuits, gates, simulator, noise models, compiler, backends, and visualization from the ferriq package."
---

# Python API reference

The `ferriq` package is a PyO3 extension built from the Rust core, plus thin
pure-Python layers for gates, noise, simulation, and visualization. The
sections below are generated from the docstrings shipped in the package
(`help(ferriq.CircuitBuilder)` shows the same text interactively).

## Core types (`ferriq`)

The circuit-construction primitives: a mutable builder, the immutable
circuit it produces, and the qubit/parameter types gates operate on.

```{eval-rst}
.. autoclass:: ferriq.CircuitBuilder
   :members:

.. autoclass:: ferriq.Circuit
   :members:

.. autoclass:: ferriq.QubitId
   :members:

.. autoclass:: ferriq.Parameter
   :members:
```

### Exceptions

```{eval-rst}
.. autoclass:: ferriq.QuantumException
   :members:

.. autoclass:: ferriq.InvalidQubitError
   :members:

.. autoclass:: ferriq.InvalidGateError
   :members:

.. autoclass:: ferriq.InvalidParameterError
   :members:
```

## Gates (`ferriq.gates`)

Gate classes and their lowercase factory functions, covering the full
standard gate set (single-qubit, parameterized, two-qubit, three-qubit, and
custom unitaries). The module docstring below lists the categories;
`automodule` pulls in every public name rather than one `autoclass` block
per gate.

```{eval-rst}
.. automodule:: ferriq.gates
   :members:
```

## Simulation (`ferriq.simulation`, re-exported at top level)

Runs a built `Circuit` and returns state vectors, probabilities, or
measurement counts.

```{eval-rst}
.. autoclass:: ferriq.Simulator
   :members:

.. autoclass:: ferriq.SimulatorConfig
   :members:

.. autoclass:: ferriq.SimulationResult
   :members:
```

## Noise (`ferriq.noise`, re-exported at top level)

Channels and hardware noise models for simulating circuits with realistic
error. See the [noise guide](../guide/noise.md) for how these combine.

```{eval-rst}
.. autoclass:: ferriq.DepolarizingChannel
   :members:

.. autoclass:: ferriq.AmplitudeDamping
   :members:

.. autoclass:: ferriq.PhaseDamping
   :members:

.. autoclass:: ferriq.ReadoutError
   :members:

.. autoclass:: ferriq.HardwareNoiseModel
   :members:
```

## Compiler

Optimization passes and circuit metrics, run from Python without touching
the Rust API directly.

```{eval-rst}
.. autoclass:: ferriq.Compiler
   :members:

.. autoclass:: ferriq.OptimizationLevel
   :members:

.. autoclass:: ferriq.CircuitAnalysis
   :members:
```

## Backends

Execution targets: an in-process local simulator backend, and an IBM
Quantum backend for real hardware.

```{eval-rst}
.. autoclass:: ferriq.LocalSimulatorBackend
   :members:

.. autoclass:: ferriq.LocalSimulatorConfig
   :members:

.. autoclass:: ferriq.IBMConfig
   :members:

.. autoclass:: ferriq.IBMQuantumBackend
   :members:

.. autoclass:: ferriq.BackendResult
   :members:

.. autoclass:: ferriq.JobStatus
   :members:

.. autoclass:: ferriq.BackendType
   :members:
```

## Qiskit bridge (`ferriq.qiskit`)

This module is only importable with Qiskit 1.2 or later installed
(`pip install "ferriq[qiskit]"`), so it isn't autodoc'd here — the docs
build doesn't carry an optional dependency most readers won't install
just to render a reference page. See the [Qiskit guide](../guide/qiskit.md)
for usage.

| Name | Description |
|------|-------------|
| `FerriqSampler(*, default_shots=1024, seed=None)` | Qiskit `BaseSamplerV2`; `run(pubs, shots=None)` returns a `PrimitiveJob` |
| `FerriqEstimator(*, default_precision=0.0, seed=None)` | Qiskit `BaseEstimatorV2`; `run(pubs, precision=None)` returns a `PrimitiveJob` |
| `to_ferriq(circuit)` | Converts a Qiskit circuit with no free parameters to a Ferriq `Circuit` |

## Visualization (`ferriq.visualization`)

Matplotlib-backed plotting for measurement counts and single-qubit Bloch
vectors. Requires `matplotlib`; raises `ImportError` with an install hint
if it's missing.

```{eval-rst}
.. automodule:: ferriq.visualization
   :members: plot_histogram, plot_bloch_vector
```

## Typing

The package ships a `py.typed` marker, so type checkers pick up the
annotations automatically.
