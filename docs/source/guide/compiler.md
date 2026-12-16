---
myst:
  html_meta:
    description: "Ferriq's circuit compiler: gate fusion, commutation, dead-code elimination, template matching, and optimization pipelines for quantum circuits."
---

# Circuit compiler

`ferriq-compiler` rewrites circuits into cheaper forms that give the same
result. The simulator can run it for you
(`SimulatorConfig::with_optimization_level`), or you can run the passes
yourself.

```{note}
Optimization passes such as gate fusion are part of the stable core. Gate
decomposition and hardware-aware compilation are experimental, and their
APIs may change in any release.
```

## Optimization passes

| Pass | What it does |
|------|--------------|
| **Gate fusion** | Combines adjacent single-qubit gates on the same qubit into one composite gate (one matrix multiply instead of several) |
| **Gate commutation** | Reorders commuting gates to expose further fusion and cancellation opportunities |
| **Dead code elimination** | Removes gates that provably cannot affect measurement outcomes |
| **Template substitution** | Rewrites known gate patterns into cheaper equivalents |
| **Advanced template matching** | Larger pattern database with cost-driven matching |

## Running a single pass

Gate fusion, for example:

```rust
use ferriq::compiler::fusion::fuse_single_qubit_gates;
use ferriq::core::{Circuit, Gate, QubitId};
use ferriq::gates::standard::{Hadamard, PauliX, TGate};
use std::sync::Arc;

let mut circuit = Circuit::new(1);
let q0 = QubitId::new(0);
circuit.add_gate(Arc::new(Hadamard) as Arc<dyn Gate>, &[q0]).unwrap();
circuit.add_gate(Arc::new(TGate) as Arc<dyn Gate>, &[q0]).unwrap();
circuit.add_gate(Arc::new(PauliX) as Arc<dyn Gate>, &[q0]).unwrap();

let optimized = fuse_single_qubit_gates(&circuit, None).unwrap();
assert!(optimized.len() < circuit.len()); // 3 gates -> 1 fused gate
```

The math: sequential unitaries compose by matrix multiplication,
`U₃(U₂(U₁|ψ⟩)) = (U₃·U₂·U₁)|ψ⟩`, so the fused gate's matrix is the product
of the individual matrices (rightmost applied first).

## Pipelines

Passes compose into pipelines that run until a fixed point or a
configurable iteration budget. Full code and captured output for all of the
following are on the
[gates and compiler examples page](../examples/gates-compiler.md):

| Shows | Gallery entry |
|-------|---------------|
| Basic pass pipeline | [Optimization pipeline and levels](../examples/gates-compiler.md#optimization-pipeline-and-levels) |
| Multi-pass pipelines with cost models | [Advanced pipeline: adaptive and hardware-aware compilation](../examples/gates-compiler.md#advanced-pipeline-adaptive-and-hardware-aware-compilation) |
| Fusion in isolation | [Gate fusion](../examples/gates-compiler.md#gate-fusion) |
| Commutation analysis | [Gate commutation rules](../examples/gates-compiler.md#gate-commutation-rules) |
| Template-based rewrites | [Template matching](../examples/gates-compiler.md#template-matching) |
| Decomposing multi-qubit gates | [Gate decomposition](../examples/gates-compiler.md#gate-decomposition) |
| Depth/width/gate-count analysis | [Circuit analysis and resource estimation](../examples/gates-compiler.md#circuit-analysis-and-resource-estimation) |
| Lazy pass evaluation and result caching | [Lazy gate evaluation](../examples/gates-compiler.md#lazy-gate-evaluation) and [Compilation caching](../examples/gates-compiler.md#compilation-caching) |
| Building execution plans for the simulator | [Execution planning](../examples/gates-compiler.md#execution-planning) |

## Writing your own pass

A pass implements the `OptimizationPass` trait (take a circuit, return a
transformed circuit plus a "changed" indicator). Look at
`DeadCodeElimination` or `GateCommutation` in `ferriq-compiler/src/` as
templates, and add property tests that check semantic equivalence. The
existing test suites show the pattern (e.g. comparing state vectors before
and after optimization on random circuits).

More detail: the [compiler README](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/README.md).
