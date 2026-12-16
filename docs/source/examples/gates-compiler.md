---
myst:
  html_meta:
    description: "Runnable Ferriq gate and compiler examples: custom gates, compile-time matrices, lookup tables, optimization pipelines, caching, fusion, decomposition, commutation, and execution planning."
---

# Gates and compiler

Each example below is a complete program. Paste it into `src/main.rs` after
`cargo add ferriq` and run with `cargo run --release` (several of these
benchmark compile passes or rotation lookups, so a release build matters for
the timing numbers). Output shown is from a real run; timing figures are
marked as varying since they depend on the machine running them.

## Custom gate construction

`CustomGateBuilder` validates unitarity (and, optionally, Hermiticity) from a
raw 2x2 matrix; `ParametricCustomGateBuilder` builds gates whose matrix is
recomputed from a closure each time its parameters change.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::gate::Gate;
use ferriq::gates::custom::CustomGateBuilder;
use ferriq::Complex64;
use std::f64::consts::SQRT_2;

fn main() {
    let inv_sqrt2 = 1.0 / SQRT_2;
    let hadamard = CustomGateBuilder::new("CustomH")
        .matrix_2x2([
            [Complex64::new(inv_sqrt2, 0.0), Complex64::new(inv_sqrt2, 0.0)],
            [Complex64::new(inv_sqrt2, 0.0), Complex64::new(-inv_sqrt2, 0.0)],
        ])
        .description("Custom Hadamard gate with normalized entries")
        .build()
        .expect("Failed to create Hadamard gate");

    println!("Created: {}", hadamard.name());
    println!("Is Unitary: {}", hadamard.is_unitary());
    println!("Is Hermitian: {}", hadamard.is_hermitian());

    let invalid = CustomGateBuilder::new("Invalid")
        .matrix_2x2([
            [Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)],
            [Complex64::new(0.0, 0.0), Complex64::new(0.5, 0.0)],
        ])
        .build();

    match invalid {
        Err(e) => println!("Expected error for non-unitary matrix: {}", e),
        _ => println!("Unexpected: non-unitary matrix was accepted!"),
    }
}
```

```text
Created: CustomH
Is Unitary: true
Is Hermitian: true
Expected error for non-unitary matrix: Matrix is not unitary: max deviation 7.50e-1 exceeds tolerance 1.00e-10. Ensure U†U = I where U† is the conjugate transpose.
```

The full source adds a Hermiticity-requiring builder, a `ParametricRX` gate
whose matrix updates in place when its angle parameter changes, a
`GateRegistry` holding three custom Pauli gates queryable by name or qubit
count, gate composition (`X · X = I`, verified by fidelity), adjoint
construction (`S · S† = I`), and auto-generated controlled variants (X → CX →
CCX) — see
[`ferriq-gates/examples/custom_gates_tutorial.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-gates/examples/custom_gates_tutorial.rs).

## Compile-time gate matrices

Standard gates (H, X, Y, Z, S, T, CNOT, CZ, SWAP, iSWAP) store their matrices
as compile-time constants — no runtime computation at all. Parameterized
gates (RX, RY, RZ, Phase) compute their matrix from the angle on each call.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::gate::Gate;
use ferriq::gates::{matrices, standard::*};
use ferriq::Complex64;
use std::f64::consts::PI;

fn print_matrix_2x2(name: &str, matrix: &[[Complex64; 2]; 2]) {
    println!("{} gate matrix:", name);
    for row in matrix {
        print!("  [");
        for (i, val) in row.iter().enumerate() {
            if i > 0 { print!(",  "); }
            print!("{:>8.4}{:>+8.4}i", val.re, val.im);
        }
        println!("]");
    }
}

fn main() {
    print_matrix_2x2("Hadamard (H)", &matrices::HADAMARD);
    print_matrix_2x2("Pauli-Y", &matrices::PAULI_Y);

    let rz_gate = RotationZ::new(PI / 4.0);
    print_matrix_2x2("RZ(π/4)", &rz_gate.matrix());

    let h = Hadamard;
    println!("Hadamard: unitary={}, hermitian={}", h.is_unitary(), h.is_hermitian());
}
```

```text
Hadamard (H) gate matrix:
  [  0.7071 +0.0000i,    0.7071 +0.0000i]
  [  0.7071 +0.0000i,   -0.7071 +0.0000i]
Pauli-Y gate matrix:
  [  0.0000 +0.0000i,    0.0000 -1.0000i]
  [  0.0000 +1.0000i,    0.0000 +0.0000i]
RZ(π/4) gate matrix:
  [  0.9239 -0.3827i,    0.0000 +0.0000i]
  [  0.0000 +0.0000i,    0.9239 +0.3827i]
Hadamard: unitary=true, hermitian=true
```

The full source prints every standard single- and two-qubit matrix, shows
both the static (`Hadamard::matrix()`) and trait-based (`gate.matrix()`)
access paths, and covers RX, RY, and the general `Phase` gate at several
angles — see
[`ferriq-gates/examples/gate_matrices.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-gates/examples/gate_matrices.rs).

## Lookup tables for small-angle rotations

`RotationLookupTable` precomputes RX/RY/RZ matrices at fixed angle steps and
interpolates between them — useful when a VQE or QAOA loop evaluates the same
rotation gates at many nearby angles.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::gates::lookup::{LookupConfig, RotationLookupTable};
use ferriq::gates::matrices;
use std::f64::consts::PI;

fn main() {
    let config = LookupConfig::new()
        .max_angle(PI / 4.0)
        .num_entries(1024)
        .interpolation_enabled(true);
    let table = RotationLookupTable::new(config);

    println!("{}", table.stats());

    let small_angle: f64 = 0.01;
    let matrix_lookup = table.rx_matrix(small_angle);
    let matrix_direct = matrices::rotation_x(small_angle);

    let mut max_error: f64 = 0.0;
    for i in 0..2 {
        for j in 0..2 {
            max_error = max_error
                .max((matrix_lookup[i][j].re - matrix_direct[i][j].re).abs())
                .max((matrix_lookup[i][j].im - matrix_direct[i][j].im).abs());
        }
    }
    println!("Max error vs. direct computation: {:.2e}", max_error);
}
```

```text
RotationLookupTable Stats:
- Entries: 1024
- Max angle: 0.785398 rad (45.00°)
- Angle step: 0.000768 rad (0.0440°)
- Interpolation: enabled
- Memory: 16384 bytes (16.00 KB)
Max error vs. direct computation: 1.81e-9
```

The full source also builds pre-configured tables for general use (2048
entries), high precision (4096 entries), and memory-constrained use (512
entries); wraps a table in `OptimizedRotationX/Y/Z` gate structs; and runs a
100,000-iteration throughput comparison between direct computation and
lookup with/without interpolation — see
[`ferriq-gates/examples/lookup_table_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-gates/examples/lookup_table_demo.rs).
On the machine behind this page, direct computation of a single matrix at
these angle counts was fast enough that the benchmark noise exceeded the
real signal (lookup appeared no faster, and the interpolated table appeared
slower by chance); re-run it yourself and expect the lookup path to win once
the angle count and iteration count are large enough to amortize the table
setup cost. Timing numbers throughout vary by machine and run.

## Diagonal gate optimization

Phase-family gates (Z, S, T, Phase, RZ) act on only the diagonal of a
single-qubit matrix. `apply_diagonal_gate` takes the two diagonal entries
directly and skips the full 2x2 matrix multiply, with SIMD paths for larger
qubit counts.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::Complex64;
use ferriq::state::DenseState;
use std::time::Instant;

fn main() {
    let mut state = DenseState::new(2).unwrap();
    let h = 1.0 / 2.0_f64.sqrt();
    let hadamard = [
        [Complex64::new(h, 0.0), Complex64::new(h, 0.0)],
        [Complex64::new(h, 0.0), Complex64::new(-h, 0.0)],
    ];
    state.apply_single_qubit_gate(&hadamard, 0).unwrap();
    state.apply_single_qubit_gate(&hadamard, 1).unwrap();

    let z_diag = [Complex64::new(1.0, 0.0), Complex64::new(-1.0, 0.0)];
    state.apply_diagonal_gate(z_diag, 0).unwrap();
    println!("Final state is normalized: {}", state.is_normalized(1e-10));

    // Benchmark: general 2x2 matrix multiply vs. diagonal fast path
    let num_qubits = 20;
    let mut state1 = DenseState::new(num_qubits).unwrap();
    let z_matrix = [
        [Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)],
        [Complex64::new(0.0, 0.0), Complex64::new(-1.0, 0.0)],
    ];
    let start = Instant::now();
    for _ in 0..1000 {
        state1.apply_single_qubit_gate(&z_matrix, 0).unwrap();
    }
    let general_duration = start.elapsed();

    let mut state2 = DenseState::new(num_qubits).unwrap();
    let start = Instant::now();
    for _ in 0..1000 {
        state2.apply_diagonal_gate(z_diag, 0).unwrap();
    }
    let diagonal_duration = start.elapsed();

    println!(
        "Speedup: {:.2}x faster",
        general_duration.as_secs_f64() / diagonal_duration.as_secs_f64()
    );
}
```

```text
Final state is normalized: true
Speedup: 3.85x faster      # timing varies per run
```

The full source also runs a 4-qubit VQE-like circuit (Hadamard layer, RZ
rotation layer via diagonal gates, CNOT entangling layer, another diagonal
Phase layer) and checks the resulting state's ⟨Z₀⟩ expectation value — see
[`examples/diagonal_gate_optimization.rs`](https://github.com/glanzz/ferriq/blob/main/examples/diagonal_gate_optimization.rs).
That file lives at the repository root rather than inside a crate's
`examples/` directory, so it has no Cargo package to run it through directly —
and even wired into one it will not compile as written, because its VQE
section's untyped `let params = [0.5, 1.2, 0.8, 1.5]` leaves the array as an
ambiguous `{float}` that `.cos()`/`.sin()` can't resolve (`error[E0689]: can't
call method 'cos' on ambiguous numeric type '{float}'`). Annotating it as
`let params: [f64; 4] = [...]` fixes it. The snippet above is adapted from the
file's logic, carries that annotation, and runs standalone once pasted into
your own `src/main.rs`.

## Optimization pipeline and levels

`create_compiler(OptimizationLevel)` builds a preset pipeline (O0 through
O3); `PipelineBuilder` composes passes explicitly for custom configurations.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::{create_compiler, OptimizationLevel, PipelineBuilder};
use ferriq::core::{gate::Gate, Circuit, QubitId};
use ferriq::Complex64;
use std::sync::Arc;

#[derive(Debug)]
struct DemoGate {
    name: String,
    matrix: Vec<Complex64>,
}

impl Gate for DemoGate {
    fn name(&self) -> &str { &self.name }
    fn num_qubits(&self) -> usize { 1 }
    fn matrix(&self) -> Option<Vec<Complex64>> { Some(self.matrix.clone()) }
}

fn pauli_x() -> Arc<DemoGate> {
    Arc::new(DemoGate {
        name: "X".to_string(),
        matrix: vec![
            Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0),
            Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0),
        ],
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(1);
    let x = pauli_x();
    circuit.add_gate(x.clone(), &[QubitId::new(0)])?;
    circuit.add_gate(x.clone(), &[QubitId::new(0)])?; // X-X cancels

    for level in [OptimizationLevel::O0, OptimizationLevel::O1, OptimizationLevel::O2, OptimizationLevel::O3] {
        let mut test_circuit = circuit.clone();
        let compiler = create_compiler(level);
        let result = compiler.compile(&mut test_circuit)?;
        println!("{:?}: {} gates → {} gates ({}μs)", level, circuit.len(), test_circuit.len(), result.total_time_us);
    }

    let mut custom_circuit = circuit.clone();
    let custom_compiler = PipelineBuilder::new()
        .with_dead_code_elimination()
        .with_gate_fusion()
        .max_iterations(5)
        .build();
    custom_compiler.compile(&mut custom_circuit)?;
    println!("Custom pipeline: {} gates → {} gates", circuit.len(), custom_circuit.len());

    Ok(())
}
```

```text
O0: 2 gates → 2 gates (0μs)       # timing varies per run
O1: 2 gates → 0 gates (29μs)      # timing varies per run
O2: 2 gates → 0 gates (8μs)       # timing varies per run
O3: 2 gates → 0 gates (7μs)       # timing varies per run
Custom pipeline: 2 gates → 0 gates
```

The full source builds an 8-gate circuit with three independent
cancel-to-identity patterns across 3 qubits (all of which O1 through O3
remove entirely), reports per-pass application counts and timings for a
custom dead-code-elimination-plus-fusion pipeline, and builds a
high-performance pipeline adding commutation and template substitution with
a minimum benefit-score filter — see
[`ferriq-compiler/examples/pipeline_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/pipeline_demo.rs).

## Gate fusion

`fuse_single_qubit_gates` merges consecutive single-qubit gates on the same
qubit into one matrix, eliminating identity results automatically; two-qubit
gates break a fusion chain.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::fusion::fuse_single_qubit_gates;
use ferriq::core::gate::Gate;
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::{Hadamard, PauliX, PauliY, PauliZ, SGate, TGate};
use std::sync::Arc;

fn main() {
    let mut circuit = Circuit::new(2);
    let q0 = QubitId::new(0);
    let q1 = QubitId::new(1);

    circuit.add_gate(Arc::new(Hadamard) as Arc<dyn Gate>, &[q0]).unwrap();
    circuit.add_gate(Arc::new(SGate) as Arc<dyn Gate>, &[q0]).unwrap();
    circuit.add_gate(Arc::new(TGate) as Arc<dyn Gate>, &[q0]).unwrap();
    circuit.add_gate(Arc::new(Hadamard) as Arc<dyn Gate>, &[q0]).unwrap();
    circuit.add_gate(Arc::new(PauliX) as Arc<dyn Gate>, &[q1]).unwrap();
    circuit.add_gate(Arc::new(PauliY) as Arc<dyn Gate>, &[q1]).unwrap();
    circuit.add_gate(Arc::new(PauliZ) as Arc<dyn Gate>, &[q1]).unwrap();

    println!("Original: {} operations", circuit.len());
    let optimized = fuse_single_qubit_gates(&circuit, None).unwrap();
    println!("Optimized: {} operations", optimized.len());
    for (i, op) in optimized.operations().enumerate() {
        println!("  {}: {} - {}", i, op, op.gate().description());
    }
}
```

```text
Original: 7 operations
Optimized: 2 operations
  0: FUSED(q0) - Fused gate: H → S → T → H
  1: FUSED(q1) - Fused gate: X → Y → Z
```

The full source also fuses a rotation-gate chain into a single matrix, shows
how a two-qubit CNOT splits one fusion chain into two, demonstrates full
identity elimination (H-X-X-H fuses away to nothing), and configures
`FusionConfig` with a `max_fusion_size` cap and with identity elimination
turned off — see
[`ferriq-compiler/examples/gate_fusion.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/gate_fusion.rs).

## Compilation caching

`CachedCompiler` fingerprints a circuit and skips recompilation on a cache
hit; `SharedCachedCompiler` wraps the same cache in an `Arc` for use across
threads.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::{
    cache::CircuitFingerprint,
    pipeline::{create_compiler, OptimizationLevel},
    CachedCompiler,
};
use ferriq::core::{gate::Gate, Circuit, QubitId};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug)]
struct MockGate { name: String }
impl Gate for MockGate {
    fn name(&self) -> &str { &self.name }
    fn num_qubits(&self) -> usize { if self.name == "H" { 1 } else { 1 } }
}

fn sample_circuit() -> Circuit {
    let mut circuit = Circuit::new(2);
    let x = Arc::new(MockGate { name: "X".to_string() });
    circuit.add_gate(x.clone(), &[QubitId::new(0)]).unwrap();
    circuit.add_gate(x.clone(), &[QubitId::new(0)]).unwrap();
    circuit
}

fn main() {
    let compiler = create_compiler(OptimizationLevel::O2);
    let mut cached_compiler = CachedCompiler::new(compiler, 100);

    let mut circuit1 = sample_circuit();
    println!("Fingerprint: 0x{:x}", CircuitFingerprint::compute(&circuit1).value());

    let start = Instant::now();
    let result1 = cached_compiler.compile(&mut circuit1).unwrap();
    let time1 = start.elapsed();
    println!("First compile: cached={}, {:?}", result1.is_cached(), time1);

    let mut circuit2 = sample_circuit();
    let start = Instant::now();
    let result2 = cached_compiler.compile(&mut circuit2).unwrap();
    let time2 = start.elapsed();
    println!("Second compile (identical circuit): cached={}, {:?}", result2.is_cached(), time2);

    println!("{}", cached_compiler.cache().statistics());
}
```

```text
Fingerprint: 0xb60758f5e4bf3d15
First compile: cached=false, 18.292µs         # timing varies per run
Second compile (identical circuit): cached=true, 1.792µs   # timing varies per run
Hits: 1
Misses: 1
Hit rate: 50.0%
```

The full source also benchmarks 100 compiles across 10 repeating circuit
patterns (95% hit rate, 2.6x speedup over uncached), demonstrates LRU
eviction with a 5-entry cache fed 10 unique circuits, exercises
`SharedCachedCompiler` across 3 simulated threads sharing one cache (83.3%
hit rate), and shows disabling and clearing the cache — see
[`ferriq-compiler/examples/caching_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/caching_demo.rs).

## Circuit analysis and resource estimation

`CircuitAnalysis::analyze` reports gate counts, depth, and parallelism;
`ResourceEstimate` projects memory and execution time, including the largest
qubit count that fits a given RAM budget.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::{CircuitAnalysis, ResourceEstimate};
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::{CNot, Hadamard};
use std::sync::Arc;

fn main() {
    let mut circuit = Circuit::new(2);
    circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)]).unwrap();
    circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)]).unwrap();

    match CircuitAnalysis::analyze(&circuit) {
        Ok(analysis) => println!("{}", analysis),
        Err(e) => eprintln!("Error analyzing circuit: {}", e),
    }

    for qubits in [20, 30, 35] {
        let circuit = Circuit::new(qubits);
        if let Ok(resources) = ResourceEstimate::from_circuit(&circuit) {
            let memory_str = ResourceEstimate::format_memory(resources.dense_memory_bytes);
            let fits = resources.fits_in_memory(32 * 1024 * 1024 * 1024);
            println!("{} qubits: {} {}", qubits, memory_str, if fits { "✓" } else { "✗" });
        }
    }

    println!("Max qubits in 32 GB: {}", ResourceEstimate::max_qubits_for_memory(32 * 1024 * 1024 * 1024));
}
```

```text
=== Circuit Analysis ===

Circuit Statistics:
  Qubits: 2
  Total gates: 2
  Circuit depth: 2
  Gate breakdown:
    Single-qubit: 1
    Two-qubit: 1
    Multi-qubit: 0
  Gate counts by type:
    CNOT: 1
    H: 1
  Metrics:
    Gate density: 1.00
    Two-qubit fraction: 50.00%

Resource Estimate:
  Memory requirements:
    Dense state: 64 bytes
  Estimated execution time: 1.10 µs

20 qubits: 16.00 MB ✓
30 qubits: 16.00 GB ✓
35 qubits: 512.00 GB ✗
Max qubits in 32 GB: 31
```

The full source also analyzes a 33-gate QAOA-style circuit and a 30-gate deep
circuit, flags circuits with a high two-qubit gate fraction as expensive on
real hardware, and scans qubit counts from 10 to 40 against both a 32 GB and
a 64 GB memory budget — see
[`ferriq-compiler/examples/circuit_analysis.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/circuit_analysis.rs).

## Gate commutation rules

`GateCommutation` reorders gates that provably commute — same-axis rotations,
diagonal gates (Z, S, T), and several CNOT/CZ patterns — to expose more
fusion and cancellation opportunities for later passes.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::passes::{GateCommutation, OptimizationPass};
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::{PauliX, RotationX};
use std::sync::Arc;

fn main() {
    let mut circuit = Circuit::new(2);
    circuit.add_gate(Arc::new(RotationX::new(std::f64::consts::PI / 4.0)), &[QubitId::new(0)]).unwrap();
    circuit.add_gate(Arc::new(PauliX), &[QubitId::new(1)]).unwrap();
    circuit.add_gate(Arc::new(RotationX::new(std::f64::consts::PI / 8.0)), &[QubitId::new(0)]).unwrap();

    println!("Before:");
    for (i, op) in circuit.operations().enumerate() {
        println!("  [{}] {}({})", i, op.gate().name(), op.qubits()[0].index());
    }

    let pass = GateCommutation::new();
    let modified = pass.apply(&mut circuit).unwrap();

    println!("After (modified: {}):", modified);
    for (i, op) in circuit.operations().enumerate() {
        println!("  [{}] {}", i, op.gate().name());
    }
}
```

```text
Before:
  [0] RX(0)
  [1] X(1)
  [2] RX(0)
After (modified: true):
  [0] RX
  [1] RX
  [2] X
```

The full source runs five scenarios: diagonal-gate grouping (Z-S-T all on one
qubit, which turns out already adjacent so nothing moves), this same-axis
rotation grouping, two CNOT-commutation patterns (same control and same
target), mixed single/two-qubit rules (Z commuting through a CNOT control, X
through a CNOT target, diagonal gates through CZ), and a 7-gate scenario
combining several of these at once — see
[`ferriq-compiler/examples/commutation_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/commutation_demo.rs).

## Execution planning

`ExecutionPlanner` groups a circuit's gates into parallel layers and
estimates wall-clock time per layer, using either default or custom
per-gate-name timings.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::execution_plan::ExecutionPlanner;
use ferriq::core::{gate::Gate, Circuit, QubitId};
use std::sync::Arc;

#[derive(Debug)]
struct MockGate { name: String }
impl Gate for MockGate {
    fn name(&self) -> &str { &self.name }
    fn num_qubits(&self) -> usize { if self.name == "CNOT" { 2 } else { 1 } }
}

fn main() {
    let mut circuit = Circuit::new(3);
    let h = Arc::new(MockGate { name: "H".to_string() });
    let cnot = Arc::new(MockGate { name: "CNOT".to_string() });

    circuit.add_gate(h.clone(), &[QubitId::new(0)]).unwrap();
    circuit.add_gate(h.clone(), &[QubitId::new(1)]).unwrap();
    circuit.add_gate(h.clone(), &[QubitId::new(2)]).unwrap();
    circuit.add_gate(cnot.clone(), &[QubitId::new(0), QubitId::new(1)]).unwrap();
    circuit.add_gate(cnot.clone(), &[QubitId::new(1), QubitId::new(2)]).unwrap();

    let planner = ExecutionPlanner::new();
    let plan = planner.generate_plan(&circuit);

    println!("Depth: {} layers", plan.depth);
    println!("Parallelism factor: {:.2}x", plan.parallelism_factor);
    println!("Estimated time: {:.2} µs", plan.total_time);
    for (i, layer) in plan.layers.iter().enumerate() {
        println!("  Layer {}: {} gates, {:.2} µs", i, layer.gates.len(), layer.estimated_time);
    }
}
```

```text
Depth: 3 layers
Parallelism factor: 1.67x
Estimated time: 21.00 µs
  Layer 0: 3 gates, 1.00 µs
  Layer 1: 1 gates, 10.00 µs
  Layer 2: 1 gates, 10.00 µs
```

The full source also compares fully sequential vs. fully parallel vs. mixed
circuits side by side, measures the plan improvement from O2 optimization on
a circuit with cancelling gate pairs (66.7% reduction in gates, depth, and
time), renders an ASCII layer-by-layer qubit activity diagram, overrides
per-gate timing with `set_gate_time`, and scans circuits from 10 to 100 gates
— see
[`ferriq-compiler/examples/execution_plan_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/execution_plan_demo.rs).

## Gate decomposition

Covers single-qubit Euler decomposition (ZYZ, ZXZ, U3), two-qubit
decomposition into CNOTs, multi-qubit decomposition (Toffoli, Fredkin,
multi-controlled X), Clifford+T synthesis, and the native basis gate sets of
IBM, Google, Rigetti, and IonQ hardware.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::decomposition::{
    clifford_t::CliffordTDecomposer,
    single_qubit::{EulerAngles, EulerBasis, SingleQubitDecomposer},
    BasisGateSet,
};
use std::f64::consts::PI;

fn main() {
    let decomposer = SingleQubitDecomposer::new(EulerBasis::ZYZ);
    println!("Basis: {}", decomposer.name());

    let angles = EulerAngles::new(0.0, 0.0, PI / 2.0, PI);
    println!("Hadamard angles: α={:.4} β={:.4} γ={:.4} δ={:.4}", angles.alpha, angles.beta, angles.gamma, angles.delta);

    let ct = CliffordTDecomposer::new();
    println!("Rz(π/4) = {:?}", ct.decompose_rz(PI / 4.0).unwrap());

    let ibm = BasisGateSet::IBM;
    let gates: Vec<_> = ibm.gates().iter().map(|g| g.name()).collect();
    println!("IBM native gates: {:?}", gates);
}
```

```text
Basis: ZYZ
Hadamard angles: α=0.0000 β=0.0000 γ=1.5708 δ=3.1416
Rz(π/4) = [T]
IBM native gates: ["U1", "U2", "U3", "CNOT"]
```

The full source also decomposes SWAP and iSWAP into CNOT sequences, converts
between CNOT and CZ entangling gates, decomposes Toffoli two ways (15 gates
relative-phase, or 19 gates with an ancilla) and Fredkin (17 gates), tabulates
multi-controlled-X cost from 1 to 5 controls, counts T-gates and T-depth in a
hand-built circuit, lists the native gate sets of Google Sycamore, Rigetti,
and IonQ, and walks through `DecompositionConfig`'s basic and aggressive
optimization levels — see
[`ferriq-compiler/examples/gate_decomposition.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/gate_decomposition.rs).

## Lazy gate evaluation

`LazyExecutor` defers matrix computation until a gate actually runs, caching
matrices for repeated parameters and optionally fusing adjacent single-qubit
gates first.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::lazy::{LazyConfig, LazyExecutor};
use ferriq::core::circuit_builder::CircuitBuilder;
use ferriq::gates::standard::{CNot, Hadamard};
use ferriq::state::StateVector;
use std::sync::Arc;

fn main() {
    let mut builder = CircuitBuilder::<2>::new();
    let [q0, q1] = builder.qubits();
    builder.apply_gate(Arc::new(Hadamard), &[q0]).unwrap();
    builder.apply_gate(Arc::new(CNot), &[q0, q1]).unwrap();
    let circuit = builder.build();

    let mut state = StateVector::new(2).unwrap();
    let mut executor = LazyExecutor::new(LazyConfig::default());
    executor.execute(&circuit, state.amplitudes_mut()).unwrap();

    for (i, amp) in state.amplitudes().iter().enumerate() {
        if amp.norm() > 1e-10 {
            println!("|{:02b}⟩: {:.4} + {:.4}i", i, amp.re, amp.im);
        }
    }
    println!("{}", executor.stats());
}
```

```text
|00⟩: 0.7071 + 0.0000i
|11⟩: 0.7071 + 0.0000i
Executor Stats:
  Matrices computed: 2
  Cache hits: 0 (0.0%)
  Cache misses: 2
  Gates fused: 0
  Batches: 1
```

The full source also replays a parameterized RX circuit 5 times to show
matrix caching across iterations (90% hit rate by the fifth run), fuses 60
Hadamard gates across 3 qubits down to 0 matrix computations with fusion
enabled (vs. 1 without), and compares 10 alternating-angle RX gates with
caching on (2 matrices computed, 80% hit rate) against caching off (10
matrices computed, no reuse) — see
[`ferriq-compiler/examples/lazy_evaluation.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/lazy_evaluation.rs).

## Advanced pipeline: adaptive and hardware-aware compilation

`AdaptiveCompiler` picks which passes to run based on the circuit's own
characteristics (commutation density, fusion density, and so on);
`CostModel` scores a circuit against a specific hardware's native gate set.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::{
    adaptive_pipeline::AdaptiveCompiler,
    circuit_analysis_pass::CircuitCharacteristics,
    hardware_aware::{CostModel, HardwareModel, HardwareType, IBMHardware},
};
use ferriq::core::{gate::Gate, Circuit, QubitId};
use std::sync::Arc;

#[derive(Debug)]
struct MockGate { name: String }
impl Gate for MockGate {
    fn name(&self) -> &str { &self.name }
    fn num_qubits(&self) -> usize { if self.name == "CNOT" { 2 } else { 1 } }
}

fn main() {
    let mut circuit = Circuit::new(2);
    let x = Arc::new(MockGate { name: "X".to_string() });
    circuit.add_gate(x.clone(), &[QubitId::new(0)]).unwrap();
    circuit.add_gate(x.clone(), &[QubitId::new(0)]).unwrap();

    let chars = CircuitCharacteristics::analyze(&circuit);
    println!("Gate count: {}, depth: {}", chars.gate_count, chars.depth);
    println!("Use DCE: {}", chars.should_use_dce());

    let adaptive = AdaptiveCompiler::new();
    let compiler = adaptive.create_for_circuit(&circuit);
    let mut circuit_mut = circuit.clone();
    let result = compiler.compile(&mut circuit_mut).unwrap();
    println!("Adaptive compile: {} → {} gates", circuit.len(), circuit_mut.len());

    let ibm = IBMHardware::new();
    println!("IBM CNOT cost: {}, native: {}", ibm.gate_cost_by_name("CNOT"), ibm.is_native("CNOT"));
    let cost_model = CostModel::new(HardwareType::IBM);
    println!("Circuit cost on IBM: {:.2}", cost_model.circuit_cost(&circuit));
    let _ = result;
}
```

```text
Gate count: 2, depth: 1
Use DCE: true
Adaptive compile: 2 → 0 gates
IBM CNOT cost: 10, native: true
Circuit cost on IBM: 20.00
```

The full source runs a 10-gate circuit with inverse pairs, diagonal gates,
fuseable gates, and an H-Z-H template through pattern analysis, an adaptive
compiler, and a three-level (`MultiLevelOptimizer`) pass sequence down to 6
gates (a 40% reduction); compares the same circuit's cost across IBM, Google,
and IonQ hardware models side by side; and prints each hardware's native gate
costs (CNOT, CZ, RZ, iSWAP, XX, RX) — see
[`ferriq-compiler/examples/advanced_pipeline_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/advanced_pipeline_demo.rs).

## Template matching

`AdvancedTemplateMatching` recognizes and rewrites known circuit identities —
H-Z-H → X, H-X-H → Z, and self-inverse pairs like X-X → ∅ — in a single pass
over the circuit.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::compiler::passes::{AdvancedTemplateMatching, OptimizationPass};
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::{Hadamard, PauliX, PauliZ};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // H-Z-H conjugation: should rewrite to X
    let mut circuit = Circuit::new(1);
    circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)])?;
    circuit.add_gate(Arc::new(PauliZ), &[QubitId::new(0)])?;
    circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)])?;
    println!("Before: {} gates", circuit.len());

    let pass = AdvancedTemplateMatching::new();
    pass.apply(&mut circuit)?;

    println!("After: {} gates", circuit.len());
    println!("Gate: {}", circuit.get_operation(0).unwrap().gate().name());

    // Self-inverse pairs: X-X and H-H both cancel to nothing
    let mut circuit2 = Circuit::new(2);
    circuit2.add_gate(Arc::new(PauliX), &[QubitId::new(0)])?;
    circuit2.add_gate(Arc::new(PauliX), &[QubitId::new(0)])?;
    circuit2.add_gate(Arc::new(Hadamard), &[QubitId::new(1)])?;
    circuit2.add_gate(Arc::new(Hadamard), &[QubitId::new(1)])?;
    println!("\nBefore: {} gates (X-X and H-H pairs)", circuit2.len());

    let pass2 = AdvancedTemplateMatching::new();
    pass2.apply(&mut circuit2)?;
    println!("After: {} gates", circuit2.len());

    Ok(())
}
```

```text
Before: 3 gates
After: 1 gates
Gate: X

Before: 4 gates (X-X and H-H pairs)
After: 0 gates
```

The full source runs five scenarios, the first three of which match the
snippet above (H-Z-H → X, H-X-H → Z, and the self-inverse-pair elimination).
Its fourth scenario chains an H-Z-H-X pattern on one qubit with an X-Y-X
pattern on another and asserts the combined result collapses to a single Y
gate — `pass.apply()` runs one pass over the circuit, and in the current
build that single pass rewrites H-Z-H to X (producing X-X adjacent to the
original X) and X-Y-X to Y, but does not re-scan its own output to cancel the
newly adjacent X-X pair, so the circuit lands at 3 gates instead of 1 and the
example's `assert_eq!` panics. Running `AdvancedTemplateMatching` a second
time on its own output (or routing it through `create_compiler`, which
iterates passes to a fixed point) resolves it — see
[`ferriq-compiler/examples/template_matching_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-compiler/examples/template_matching_demo.rs)
for the exact assertion and the fifth scenario, which runs the same kind of
pattern through the full `OptimizationLevel::O3` pipeline instead of a single
pass and completes without issue.
