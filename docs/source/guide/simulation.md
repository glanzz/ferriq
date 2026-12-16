---
myst:
  html_meta:
    description: "Simulating quantum circuits with Ferriq: SimulatorConfig presets, sparse vs dense state vectors, shots, seeding, statistics, and memory limits."
---

# Simulation

`ferriq-sim` is Ferriq's simulator. It switches between sparse and dense
states as a circuit runs, uses all cores, and can optimize a circuit before
running it.

## Quick paths

Through the fluent builder:

```rust
use ferriq::QuantumCircuit;

let mut qc = QuantumCircuit::new(2);
qc.h(0).cnot(0, 1);

let exact = qc.simulate().unwrap();                 // final state, no sampling
let shots = qc.simulate_with_shots(1024).unwrap();  // adds measurement counts
let probs = qc.probabilities().unwrap();            // exact probabilities
```

Or explicitly, with a configured simulator:

```rust
use ferriq::prelude::*;

let sim = Simulator::new(SimulatorConfig::default());
let result = sim.run(&circuit)?;
# Ok::<(), SimulatorError>(())
```

## `SimulatorConfig`

Configuration is a builder with sensible presets:

```rust
use ferriq::SimulatorConfig;

let config = SimulatorConfig::new()
    .with_shots(4096)
    .with_optimization_level(2)
    .with_seed(42)              // reproducible sampling
    .with_statistics(true)
    .with_memory_limit(8 * 1024 * 1024 * 1024); // 8 GiB
```

### Presets

| Preset | Intent |
|--------|--------|
| `SimulatorConfig::new()` / `default()` | Balanced defaults |
| `SimulatorConfig::fast()` | Speed first, with aggressive optimization |
| `SimulatorConfig::accurate()` | Favours numerical accuracy |
| `SimulatorConfig::debug()` | Deterministic, statistics-heavy runs for debugging |

### Main options

- `sparse_threshold` sets when the simulator switches between sparse and
  dense states. A sparse state's memory grows with its number of nonzero
  amplitudes, which is why 35 to 40 qubit simulations of such states fit
  in 32 GB of RAM.
- `parallel_threshold` is the smallest state size that is split across
  threads (with rayon).
- `optimize_circuit` and `optimization_level` run
  [compiler passes](compiler.md) before execution (levels 0 to 3).
- `seed` fixes the random number generator so measurement sampling repeats.
- `collect_statistics` adds execution statistics (gate timings,
  representation switches) to the result.
- `memory_limit` is a hard cap. The simulator returns an error instead of
  swapping.

Call `config.validate()` to check a configuration before use.

## Results

`SimulationResult` carries:

- the final state (`num_qubits()`, state vector access),
- `measurements: Option<MeasurementCounts>` when shots were requested,
  with `get("0101")`, `sorted()`, and iteration helpers,
- optional execution statistics.

`SimulationResult` does not implement `Display` or `Debug`-pretty
printing, so `println!("{result}")` won't compile. Print the parts you
care about instead — `MeasurementCounts` *does* implement `Display`:

```rust
let result = qc.simulate_with_shots(1024).unwrap();
println!("{} qubits", result.num_qubits());
if let Some(counts) = &result.measurements {
    println!("{counts}");                 // MeasurementCounts: Display
    println!("{:?}", counts.sorted());    // or sorted (bitstring, count) pairs
}
```

## Execution engine internals

For contributors: the `execution_engine` module contains the adaptive
executor (`adaptive.rs`), SIMD kernels (`kernels/`), parallel scheduling
(`parallel.rs`), checkpointing and recovery, result caching, and telemetry.
The [architecture overview](../architecture/index.md) describes how these
fit together, and `ferriq-sim/tests/execution_engine_internals.rs` exercises
them directly.

## GPU

GPU execution is not implemented. `ferriq-sim` has a `gpu` feature and a
`use_gpu` config flag, but every GPU entry point returns an error for now.
The CPU path is the only supported one.
