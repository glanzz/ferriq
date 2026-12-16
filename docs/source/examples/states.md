---
myst:
  html_meta:
    description: "Runnable Ferriq state examples: sparse and dense state vectors, adaptive conversion, copy-on-write branching, measurement sampling, Pauli observables, teleportation, and normalization validation."
---

# States, measurement, and observables

Each example below is a complete program. Paste it into `src/main.rs` after
`cargo add ferriq` and run with `cargo run`. Shot-based outputs (sampling,
teleportation trials) vary slightly between runs — counts shown are from one
real run.

## Adaptive sparse↔dense conversion

`AdaptiveState` starts sparse and converts to dense once density crosses a
threshold (10% by default); `SparseState` and `DenseState` also convert
manually.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::{AdaptiveState, DenseState, SparseState};
use ferriq::Complex64;

fn main() {
    println!("=== Automatic Sparse↔Dense Conversion Demo ===\n");

    println!("1. Automatic Conversion on Entangling Gates:");
    let mut state = AdaptiveState::new(10).unwrap();
    println!(
        "   Initial: {} | Density: {:.2}%",
        state.representation(),
        state.density() * 100.0
    );

    let h = 1.0 / 2.0_f64.sqrt();
    let hadamard = [
        [Complex64::new(h, 0.0), Complex64::new(h, 0.0)],
        [Complex64::new(h, 0.0), Complex64::new(-h, 0.0)],
    ];

    for qubit in 0..10 {
        let converted = state.apply_single_qubit_gate(&hadamard, qubit).unwrap();
        let stats = state.stats();
        println!(
            "   After H on qubit {}: {} | Density: {:.2}% | Memory: {} entries",
            qubit,
            stats.representation,
            stats.density * 100.0,
            stats.memory_entries
        );
        if converted {
            println!("   ✓ Automatic conversion to Dense occurred!");
        }
    }

    println!("\n2. Manual Sparse↔Dense Conversion:");
    let sparse = SparseState::new(5).unwrap();
    println!("   Sparse state: {} amplitudes stored", sparse.num_amplitudes());
    let dense = DenseState::from_sparse(&sparse).unwrap();
    println!("   Dense state: {} amplitudes (2^5 = 32)", dense.dimension());
}
```

```text
=== Automatic Sparse↔Dense Conversion Demo ===

1. Automatic Conversion on Entangling Gates:
   Initial: Sparse | Density: 0.10%
   After H on qubit 0: Sparse | Density: 0.20% | Memory: 2 entries
   After H on qubit 1: Sparse | Density: 0.39% | Memory: 4 entries
   After H on qubit 2: Sparse | Density: 0.78% | Memory: 8 entries
   After H on qubit 3: Sparse | Density: 1.56% | Memory: 16 entries
   After H on qubit 4: Sparse | Density: 3.12% | Memory: 32 entries
   After H on qubit 5: Sparse | Density: 6.25% | Memory: 64 entries
   After H on qubit 6: Dense | Density: 12.50% | Memory: 1024 entries
   ✓ Automatic conversion to Dense occurred!
   After H on qubit 7: Dense | Density: 25.00% | Memory: 1024 entries
   After H on qubit 8: Dense | Density: 50.00% | Memory: 1024 entries
   After H on qubit 9: Dense | Density: 100.00% | Memory: 1024 entries

2. Manual Sparse↔Dense Conversion:
   Sparse state: 1 amplitudes stored
   Dense state: 32 amplitudes (2^5 = 32)
```

The full source also covers a custom conversion threshold, a 20-qubit
memory-savings comparison, and density tracking across a 6-qubit circuit —
see
[`ferriq-state/examples/adaptive_conversion.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/adaptive_conversion.rs).

## Computational-basis measurement

`ComputationalBasis` measures a state once (collapsing it) or samples it many
times without collapse — the mode VQE and QAOA loops use to estimate
probabilities.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::{ComputationalBasis, DenseState};
use ferriq::Complex64;

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.state / 65536) % 32768) as f64 / 32768.0
    }
}

fn main() {
    println!("=== Computational Basis Measurement Examples ===\n");

    // Multi-shot sampling on an unequal superposition
    let amplitudes = vec![
        Complex64::new(0.6, 0.0), // |00⟩
        Complex64::new(0.8, 0.0), // |01⟩
        Complex64::new(0.0, 0.0), // |10⟩
        Complex64::new(0.0, 0.0), // |11⟩
    ];
    let state = DenseState::from_amplitudes(2, &amplitudes).unwrap();

    println!("Initial state: 0.6|00⟩ + 0.8|01⟩");
    println!("Expected probabilities: |00⟩ = 0.36, |01⟩ = 0.64");

    let measurement = ComputationalBasis::new().with_collapse(false);
    let mut rng = SimpleRng::new(42);

    let shots = 10000;
    let result = measurement
        .sample(&state, shots, &mut || rng.next())
        .unwrap();

    println!("\nSampling with {} shots:", shots);
    let bitstring_counts = result.to_bitstring_counts(2);
    let mut sorted: Vec<_> = bitstring_counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    for (bitstring, count) in sorted {
        let probability = *count as f64 / shots as f64;
        println!("  |{}⟩: {} ({:.4})", bitstring, count, probability);
    }
}
```

```text
=== Computational Basis Measurement Examples ===

Initial state: 0.6|00⟩ + 0.8|01⟩
Expected probabilities: |00⟩ = 0.36, |01⟩ = 0.64

Sampling with 10000 shots:
  |01⟩: 6426 (0.6426)   # counts vary per run
  |00⟩: 3574 (0.3574)   # counts vary per run
```

The full source also measures a single computational basis state, a
single-qubit superposition (showing collapse), a Bell state over 1000 shots,
and a 15-qubit batch-vs-single-shot performance comparison — see
[`ferriq-state/examples/computational_basis_measurement.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/computational_basis_measurement.rs).

## Copy-on-write state branching

`CowState` clones in O(1) by sharing the underlying buffer; the first
mutation after a clone triggers a real copy. Useful for exploring
measurement outcomes or checkpointing without paying for N full copies.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::CowState;
use ferriq::Complex64;

fn main() {
    println!("=== Copy-on-Write State Branching Demo ===\n");

    println!("1. Zero-Cost Cloning:");
    let state1 = CowState::new(15).unwrap();
    println!("   Created 15-qubit state (32K amplitudes)");
    println!("   Memory: {} bytes", state1.memory_stats().shared_memory);
    println!("   Ref count: {}", state1.ref_count());

    let _state2 = state1.clone();
    let _state3 = state1.clone();

    println!("   After 2 clones:");
    println!("   Ref count: {}", state1.ref_count());
    println!("   Total memory: {} bytes (shared!)", state1.memory_stats().shared_memory);

    println!("\n2. Copy-on-Write Behavior:");
    let base_state = CowState::new(10).unwrap();
    let mut branch1 = base_state.clone();

    let h = 1.0 / 2.0_f64.sqrt();
    let hadamard = [
        [Complex64::new(h, 0.0), Complex64::new(h, 0.0)],
        [Complex64::new(h, 0.0), Complex64::new(-h, 0.0)],
    ];

    let stats1 = branch1.apply_single_qubit_gate(&hadamard, 0).unwrap();
    println!("   Branch1 mutated: copied={} | refs={}", stats1.copied, branch1.ref_count());
    println!("   Base state refs: {}", base_state.ref_count());
}
```

```text
=== Copy-on-Write State Branching Demo ===

1. Zero-Cost Cloning:
   Created 15-qubit state (32K amplitudes)
   Memory: 524288 bytes
   Ref count: 1
   After 2 clones:
   Ref count: 3
   Total memory: 524288 bytes (shared!)

2. Copy-on-Write Behavior:
   Branch1 mutated: copied=true | refs=1
   Base state refs: 1
```

The full source also branches a superposition to explore two measurement
outcomes independently, simulates a variational parameter sweep, compares
memory use for 10 independent copies vs. 10 CoW clones of an 18-qubit state,
and benchmarks 100 CoW clones of a 12-qubit state — see
[`ferriq-state/examples/cow_branching.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/cow_branching.rs).

## Efficient shot sampling

Benchmarks Walker's alias method for O(1)-per-shot sampling, showing
throughput scaling with shot count and qubit count, statistical accuracy at
100,000 shots, and a speedup comparison against per-shot state copies.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::{ComputationalBasis, DenseState};
use ferriq::Complex64;
use std::time::Instant;

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.state / 65536) % 32768) as f64 / 32768.0
    }
}

fn main() {
    println!("=== Efficient Shot Sampling Demonstration ===\n");

    let num_qubits = 10;
    let shots = 100000;

    let dimension = 1 << num_qubits;
    let amplitude = Complex64::new(1.0 / (dimension as f64).sqrt(), 0.0);
    let state = DenseState::from_amplitudes(num_qubits, &vec![amplitude; dimension]).unwrap();

    let measurement = ComputationalBasis::new().with_collapse(false);
    let mut rng = SimpleRng::new(42);

    println!("State: {} qubits (uniform superposition)", num_qubits);
    println!("Shots: {}", shots);

    let start = Instant::now();
    let result = measurement
        .sample(&state, shots, &mut || rng.next())
        .unwrap();
    let elapsed = start.elapsed();

    let throughput = shots as f64 / elapsed.as_secs_f64();

    println!("\nResults:");
    println!("  Time: {:?}", elapsed);
    println!("  Throughput: {:.2} M shots/sec", throughput / 1_000_000.0);
    println!("  Unique outcomes: {} / {}", result.counts.len(), dimension);
}
```

```text
=== Efficient Shot Sampling Demonstration ===

State: 10 qubits (uniform superposition)
Shots: 100000

Results:
  Time: 48.015ms          # timing varies per run
  Throughput: 2.08 M shots/sec   # timing varies per run
  Unique outcomes: 1024 / 1024
```

The full source also scans shot counts from 10 to 100,000 and qubit counts
from 5 to 15, checks statistical error against the expected O(1/√N) falloff,
and measured a 54x speedup for batch sampling over per-shot state copies on
a 10-qubit state at 1000 shots — see
[`ferriq-state/examples/efficient_sampling_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/efficient_sampling_demo.rs).

## Pauli observable expectation values

Computes ⟨ψ|O|ψ⟩ for Pauli strings and multi-term Hamiltonians without
collapsing the state — the core operation behind VQE energy evaluation and
QAOA cost functions.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::{DenseState, PauliObservable, PauliString};
use ferriq::Complex64;

fn main() {
    println!("=== Pauli Observable Expectation Values ===\n");

    // Bell state |Φ+⟩ = (|00⟩ + |11⟩) / √2
    let bell_state = DenseState::from_amplitudes(
        2,
        &[
            Complex64::new(1.0 / 2_f64.sqrt(), 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(1.0 / 2_f64.sqrt(), 0.0),
        ],
    )
    .unwrap();

    println!("Bell state |Φ+⟩ = (|00⟩ + |11⟩) / √2");

    let zz = PauliString::from_str("ZZ").unwrap();
    let xx = PauliString::from_str("XX").unwrap();
    let yy = PauliString::from_str("YY").unwrap();

    println!("\nCorrelation measurements:");
    println!("  ⟨ZZ⟩ = {:.4} (both qubits same Z eigenvalue)", zz.expectation_value(&bell_state).unwrap());
    println!("  ⟨XX⟩ = {:.4} (maximally correlated)", xx.expectation_value(&bell_state).unwrap());
    println!("  ⟨YY⟩ = {:.4}", yy.expectation_value(&bell_state).unwrap());

    // Simplified H2 Hamiltonian: H = -1.0*ZZ + 0.5*ZI + 0.5*IZ - 0.5*XX
    let mut hamiltonian = PauliObservable::new();
    hamiltonian.add_term(PauliString::from_str("ZZ").unwrap(), -1.0);
    hamiltonian.add_term(PauliString::from_str("ZI").unwrap(), 0.5);
    hamiltonian.add_term(PauliString::from_str("IZ").unwrap(), 0.5);
    hamiltonian.add_term(PauliString::from_str("XX").unwrap(), -0.5);

    println!("\nHamiltonian: H = -1.0·ZZ + 0.5·ZI + 0.5·IZ - 0.5·XX");
    let energy = hamiltonian.expectation_value(&bell_state).unwrap();
    println!("  |Φ+⟩: E = {:.4}", energy);
}
```

```text
=== Pauli Observable Expectation Values ===

Bell state |Φ+⟩ = (|00⟩ + |11⟩) / √2

Correlation measurements:
  ⟨ZZ⟩ = 1.0000 (both qubits same Z eigenvalue)
  ⟨XX⟩ = 1.0000 (maximally correlated)
  ⟨YY⟩ = -1.0000

Hamiltonian: H = -1.0·ZZ + 0.5·ZI + 0.5·IZ - 0.5·XX
  |Φ+⟩: E = -1.5000
```

The full source also covers single-qubit `|0⟩`/`|+⟩`/`|+i⟩` observables, a
4-node MaxCut cost Hamiltonian for QAOA, and a 15-qubit performance
comparison between diagonal and non-diagonal observables — see
[`ferriq-state/examples/pauli_observables.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/pauli_observables.rs).

(quantum-teleportation)=
## Quantum teleportation

Teleports a single-qubit state from Alice to Bob using an entangled Bell
pair, mid-circuit measurement of Alice's two qubits, and classically
communicated correction gates on Bob's qubit.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::{DenseState, MidCircuitMeasurement};
use ferriq::Complex64;

/// Teleport a single-qubit state parameterized by Bloch sphere angles
/// |ψ⟩ = cos(θ/2)|0⟩ + e^(iφ)sin(θ/2)|1⟩
fn teleport_state(angles: (f64, f64)) {
    let (theta, phi) = angles;

    let alpha = Complex64::new((theta / 2.0).cos(), 0.0);
    let beta = Complex64::new((theta / 2.0).sin() * phi.cos(), (theta / 2.0).sin() * phi.sin());

    // Pre-computed state after Alice's CNOT + Hadamard on her two qubits
    // (q2 = ψ, q1 = Alice's Bell half, q0 = Bob's Bell half)
    let half = 0.5;
    let mut amplitudes = vec![Complex64::new(0.0, 0.0); 8];
    amplitudes[0b000] = alpha * half;
    amplitudes[0b001] = beta * half;
    amplitudes[0b010] = beta * half;
    amplitudes[0b011] = alpha * half;
    amplitudes[0b100] = alpha * half;
    amplitudes[0b101] = -beta * half;
    amplitudes[0b110] = -beta * half;
    amplitudes[0b111] = alpha * half;

    let mut state = DenseState::from_amplitudes(3, &amplitudes).unwrap();

    // Alice measures her two qubits (q2 and q1) -- mid-circuit measurement
    let measurement = MidCircuitMeasurement::new(vec![2, 1]);
    let mut rng_state = 0.0;
    let mut rng = || {
        rng_state = (rng_state + 0.7) % 1.0;
        rng_state
    };
    let outcomes = measurement.measure(&mut state, &mut rng).unwrap();
    let (m2, m1) = (outcomes[0].1, outcomes[1].1);

    println!("Alice's measurement outcomes: q2={}, q1={}", m2, m1);

    // Bob applies corrections based on Alice's classical bits
    if m1 == 1 {
        let amplitudes = state.amplitudes_mut();
        for idx in 0..amplitudes.len() {
            if idx & 1 == 0 {
                amplitudes.swap(idx, idx | 1);
            }
        }
    }
    if m2 == 1 {
        let amplitudes = state.amplitudes_mut();
        for (idx, amp) in amplitudes.iter_mut().enumerate() {
            if idx & 1 != 0 {
                *amp = -*amp;
            }
        }
    }

    let amps = state.amplitudes();
    let base_idx = (m2 as usize) << 2 | (m1 as usize) << 1;
    let fidelity = (alpha.conj() * amps[base_idx] + beta.conj() * amps[base_idx | 1]).norm_sqr();
    println!("Teleportation fidelity: {:.6}", fidelity);
}

fn main() {
    println!("=== Quantum Teleportation Protocol ===\n");
    println!("Teleporting |+⟩ = (|0⟩ + |1⟩)/√2:");
    teleport_state((std::f64::consts::PI / 2.0, 0.0));
}
```

```text
=== Quantum Teleportation Protocol ===

Teleporting |+⟩ = (|0⟩ + |1⟩)/√2:
Alice's measurement outcomes: q2=1, q1=0
Teleportation fidelity: 1.000000
```

The full source teleports `|0⟩`, `|1⟩`, `|+⟩`, `|−⟩`, and an arbitrary state,
each with full amplitude/fidelity printouts, then runs 100 random trials and
reports average fidelity and success rate — see
[`ferriq-state/examples/quantum_teleportation.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/quantum_teleportation.rs).
On the real run behind this page, all 100 trials teleported with fidelity
above 0.99 (average fidelity 1.000000) — expected since the protocol is
deterministic given the measurement outcomes, with no noise model applied.

## Sparse state representation

`SparseState` stores only non-zero amplitudes, tracks density as gates are
applied, and exposes a configurable threshold for when it's worth converting
to dense.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::SparseState;
use ferriq::Complex64;

fn main() {
    println!("=== Ferriq SparseState Implementation ===\n");

    let state = SparseState::new(10).unwrap();
    println!("Created 10-qubit state initialized to |0...0⟩");
    println!("  - Dimension: 2^10 = {}", state.dimension());
    println!("  - Non-zero amplitudes: {}", state.num_amplitudes());
    println!(
        "  - Density: {:.4}% (only {} bytes to store 1 amplitude!)",
        state.density() * 100.0,
        std::mem::size_of::<Complex64>()
    );

    let mut state = SparseState::new(2).unwrap();
    let h_gate = [
        Complex64::new(std::f64::consts::FRAC_1_SQRT_2, 0.0),
        Complex64::new(std::f64::consts::FRAC_1_SQRT_2, 0.0),
        Complex64::new(std::f64::consts::FRAC_1_SQRT_2, 0.0),
        Complex64::new(-std::f64::consts::FRAC_1_SQRT_2, 0.0),
    ];
    state.apply_single_qubit_gate(&h_gate, 0).unwrap();
    println!("\nAfter H on qubit 0:");
    println!("  Non-zero amplitudes: {}", state.num_amplitudes());
    println!("  Density: {:.4}%", state.density() * 100.0);
}
```

```text
=== Ferriq SparseState Implementation ===

Created 10-qubit state initialized to |0...0⟩
  - Dimension: 2^10 = 1024
  - Non-zero amplitudes: 1
  - Density: 0.0977% (only 16 bytes to store 1 amplitude!)

After H on qubit 0:
  Non-zero amplitudes: 2
  Density: 50.0000%
```

The full source also builds a Bell state with a sparse CNOT, tracks density
against a configurable conversion threshold, applies RX rotations to four
qubits of an 8-qubit state, measures and collapses a 2-qubit superposition,
and compares memory use against dense for a 20-qubit system (a 1,048,576x
savings for the `|0...0⟩` state) — see
[`ferriq-state/examples/sparse_state_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/sparse_state_demo.rs).

## State normalization validation

Checks that amplitudes stay normalized, auto-normalizes drifted states,
validates unitary gate matrices, and tracks numerical drift across a long
sequence of gate applications.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::state::validation::{
    auto_normalize, validate_normalization, validate_unitary_2x2, DEFAULT_NORM_TOLERANCE,
};
use ferriq::Complex64;

fn main() {
    println!("=== State Normalization Validation Demo ===\n");

    let good_amplitudes = vec![
        Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
        Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
    ];
    let result = validate_normalization(&good_amplitudes, DEFAULT_NORM_TOLERANCE);
    println!("Good state valid: {}", result.is_valid());
    println!("Norm: {:.10}", result.norm);

    let mut drifted = vec![Complex64::new(3.0, 0.0), Complex64::new(4.0, 0.0)];
    println!(
        "\nBefore: norm = {:.6}",
        drifted.iter().map(|a| a.norm_sqr()).sum::<f64>().sqrt()
    );
    let normalized = auto_normalize(&mut drifted, DEFAULT_NORM_TOLERANCE);
    println!("Normalization applied: {}", normalized);
    println!(
        "After: norm = {:.10}",
        drifted.iter().map(|a| a.norm_sqr()).sum::<f64>().sqrt()
    );

    let h = 1.0 / 2.0_f64.sqrt();
    let hadamard = [
        [Complex64::new(h, 0.0), Complex64::new(h, 0.0)],
        [Complex64::new(h, 0.0), Complex64::new(-h, 0.0)],
    ];
    println!("\nHadamard gate is unitary: {}", validate_unitary_2x2(&hadamard, 1e-10));
}
```

```text
=== State Normalization Validation Demo ===

Good state valid: true
Norm: 1.0000000000

Before: norm = 5.000000
Normalization applied: true
After: norm = 1.0000000000

Hadamard gate is unitary: true
```

The full source also checks probability-vector validation, NaN/infinity
detection, a `NormalizationTracker` across 20 and 100 gate applications
(drift stays below `1e-14` in both runs here), and the three
`ValidationPolicy` levels (`None`, `Critical`, `Strict`) including a
correctly-rejected bad state — see
[`ferriq-state/examples/validation_demo.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-state/examples/validation_demo.rs).
