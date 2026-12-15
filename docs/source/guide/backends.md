---
myst:
  html_meta:
    description: "Running Ferriq circuits on real hardware: the QuantumBackend trait, IBM Quantum backend, transpiler, routing, and backend selection."
---

# Hardware backends (experimental)

```{warning}
Experimental. Hardware backends, the transpiler and routing are outside
Ferriq's stable core, and their APIs may change in any release. From the
`ferriq` crate, enable them with the `experimental-backend` feature:
`ferriq = { version = "0.1", features = ["experimental-backend"] }`.
```

`ferriq-backend` puts execution targets behind one interface, so the same
circuit can run on the local simulator or a real quantum computer.

## The `QuantumBackend` trait

Every target implements `QuantumBackend` (with an `AsyncQuantumBackend`
extension for job-queue style providers). A backend advertises its
`capabilities()` (native gate set, qubit count, connectivity) and
executes circuits, returning device-format results.

Implementations in-tree:

| Backend | Module | Notes |
|---------|--------|-------|
| Local simulator | `local_simulator` | Wraps `ferriq-sim`; the default |
| IBM Quantum | `ibm_quantum` | Submits jobs to IBM Quantum services |

## IBM Quantum

```rust
use ferriq_backend::ibm_quantum::{IBMConfig, IBMQuantumBackend};

let config = IBMConfig::new(std::env::var("IBM_API_TOKEN")?);
let backend = IBMQuantumBackend::new(config, "ibm_brisbane")?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

```{warning}
Keep API tokens out of source code. Read them from the environment or a
credentials file. `IBMConfig`'s `Debug` output hides the token, and the API
URL must use https unless it points at localhost.
```

## Transpilation

Real devices support a limited native gate set and connectivity. The
`Transpiler` rewrites a logical circuit to fit:

1. Gate decomposition (`gate_decomposition`, `DecompositionRules`) breaks
   unsupported gates into native ones.
2. Qubit mapping and routing (`routing`, `QubitMapping`, `SwapStrategy`)
   places logical qubits on physical ones and inserts SWAPs where the
   coupling map requires them.
3. Optimization (`OptimizationLevel`) runs the
   [compiler passes](compiler.md) again on the transpiled circuit.

`TranspilationCost` reports the overhead (added gates and depth) so you can
compare strategies.

## Backend selection

`backend_selector` picks the best available backend for a circuit from its
capability requirements. This helps when the same program should use a
simulator locally and hardware in production.

## From Python

The Python bindings expose backend support through `ferriq`'s compiled core
(see `ferriq-py/src/backend/`), including IBM Quantum access. The interface
mirrors the Rust API.
