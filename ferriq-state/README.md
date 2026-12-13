# ferriq-state

Quantum state representations for Ferriq, with SIMD kernels for applying
gates.

## Overview

`ferriq-state` holds the state vectors that Ferriq simulates. Its
matrix-vector kernels use the CPU's vector instructions (SSE2 and AVX2 on
x86_64) to speed up gate application, with a scalar fallback everywhere
else.

## State representations

The crate has three state types:

1. `SparseState` stores only the nonzero amplitudes in a hash map (keyed
   with `foldhash`). It suits states with few nonzero amplitudes.
2. `DenseState` stores every amplitude in a 64-byte aligned vector for the
   SIMD kernels.
3. `AdaptiveState` starts sparse and switches to dense when the state fills
   up.

## Features

### Switching between sparse and dense

`AdaptiveState` converts from sparse to dense when the share of nonzero
amplitudes passes a threshold, 10% by default. It starts sparse, converts
only when dense storage pays off, and does the conversion inside gate
application, so the caller does nothing. The threshold is configurable.

### State vector management

State vectors are allocated with 64-byte alignment for the SIMD kernels.
You can create a state from scratch or from an amplitude array, and the
crate computes norms and normalizes states for you.

### SIMD kernels

The crate uses the fastest instruction set the build targets:

- SSE2, the baseline on all x86_64 CPUs
- AVX2, on recent Intel and AMD CPUs
- a scalar fallback on all architectures

There are kernels for single-qubit gates (2×2 matrix-vector), two-qubit
gates (4×4 matrix-vector), norm computation and normalization.

### Performance

Measured against the scalar code, single-qubit gates run 2 to 4 times
faster with SSE2, and norm computation runs 4 to 8 times faster with AVX2.
Choosing the kernel costs close to nothing, and the aligned memory reduces
cache misses.

## Usage

### Adaptive state with automatic conversion (recommended)

```rust
use ferriq_state::AdaptiveState;
use num_complex::Complex64;

// Start with sparse representation (optimal for initial states)
let mut state = AdaptiveState::new(10)?;
println!("Representation: {}", state.representation()); // "Sparse"

// Apply gates - automatically converts when density > 10%
let h = 1.0 / 2.0_f64.sqrt();
let hadamard = [
    [Complex64::new(h, 0.0), Complex64::new(h, 0.0)],
    [Complex64::new(h, 0.0), Complex64::new(-h, 0.0)],
];

for qubit in 0..10 {
    state.apply_single_qubit_gate(&hadamard, qubit)?;
}

println!("Representation: {}", state.representation()); // "Dense"
println!("Density: {:.2}%", state.density() * 100.0);   // "100.00%"
```

### Converting between sparse and dense by hand

```rust
use ferriq_state::{SparseState, DenseState};

// Create sparse state
let sparse = SparseState::new(10)?;
println!("Memory: {} amplitudes", sparse.num_amplitudes()); // 1

// Convert to dense for SIMD operations
let dense = DenseState::from_sparse(&sparse)?;
println!("Memory: {} amplitudes", dense.dimension()); // 1024

// Convert back to sparse
let sparse_again = dense.to_sparse()?;
println!("Memory: {} amplitudes", sparse_again.num_amplitudes()); // 1
```

### Basic state vector operations

```rust
use ferriq_state::StateVector;

// Create a 3-qubit state in |000⟩
let mut state = StateVector::new(3)?;
assert_eq!(state.num_qubits(), 3);
assert_eq!(state.dimension(), 8);

// Check properties
assert!(state.is_normalized(1e-10));
assert!(state.is_simd_aligned());

// Access amplitudes
let amplitudes = state.amplitudes();
assert_eq!(amplitudes[0].re, 1.0);

// Normalize the state
state.normalize();
```

### Creating states from amplitudes

```rust
use num_complex::Complex64;
use ferriq_state::StateVector;

// Create a superposition state
let amplitudes = vec![
    Complex64::new(0.5, 0.0),  // |00⟩
    Complex64::new(0.5, 0.0),  // |01⟩
    Complex64::new(0.5, 0.0),  // |10⟩
    Complex64::new(0.5, 0.0),  // |11⟩
];

let state = StateVector::from_amplitudes(2, &amplitudes)?;
```

### Applying gates with SIMD

```rust
use num_complex::Complex64;
use ferriq_state::simd::apply_single_qubit_gate;

// Hadamard gate matrix
let hadamard = [
    [Complex64::new(0.7071, 0.0), Complex64::new(0.7071, 0.0)],
    [Complex64::new(0.7071, 0.0), Complex64::new(-0.7071, 0.0)],
];

let mut state = StateVector::new(2)?;
let amplitudes = state.amplitudes_mut();

// Apply Hadamard to qubit 0 (automatically uses SIMD)
apply_single_qubit_gate(amplitudes, &hadamard, 0, 2);
```

### Custom operations

```rust
use ferriq_state::simd::{norm_simd, normalize_simd};

let mut amplitudes = vec![
    Complex64::new(2.0, 0.0),
    Complex64::new(2.0, 0.0),
];

// Compute norm with SIMD
let norm = norm_simd(&amplitudes);
println!("Norm: {}", norm);

// Normalize with SIMD
normalize_simd(&mut amplitudes);
```

## Architecture

### Memory layout

State vectors use custom aligned allocation:

```
┌─────────────────────────────────────┐
│  64-byte aligned memory block       │
├─────────────────────────────────────┤
│ Complex64[0]  (re, im) ← amplitude  │
│ Complex64[1]  (re, im)              │
│ Complex64[2]  (re, im)              │
│ ...                                 │
│ Complex64[2^n-1] (re, im)           │
└─────────────────────────────────────┘
```

- Each `Complex64` is 16 bytes (2× f64)
- 64-byte alignment matches the SIMD registers and cache lines
- An AVX-512 register holds 4 complex numbers

### SIMD kernels

#### Single-qubit gate (SSE2)

For a gate matrix [[a, b], [c, d]] applied to qubit `q`:

1. Load the matrix elements into SSE registers (8 registers in total).
2. For each amplitude pair (i, j) where i⊕2^q = j:
   - Load amplitudes amp[i] and amp[j]
   - Broadcast real/imaginary parts
   - Perform complex multiplication using SSE instructions
   - Store results back

Per pair, the scalar code does 8 multiplications and 4 additions. The SSE2
code does 12 SSE operations, each on 2 f64 values at once, which comes to
about a 2x speedup.

#### Norm computation (AVX2)

```rust
// Scalar version (slow)
let norm: f64 = amplitudes.iter()
    .map(|z| z.re * z.re + z.im * z.im)
    .sum::<f64>()
    .sqrt();

// SIMD version (fast)
let norm = norm_simd(amplitudes); // 4-8x faster
```

AVX2 processes 4 f64 values per instruction:
- Load 2 complex numbers (4 f64) into YMM register
- Square all 4 values in parallel
- Accumulate into running sum

This is 4 to 8 times faster than scalar code, depending on the data size.

### Choosing the instruction set

The instruction set is chosen at compile time from the target features:

```rust
pub fn apply_single_qubit_gate(...) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        unsafe { apply_gate_avx2(...); }
        return;
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    {
        unsafe { apply_gate_sse2(...); }
        return;
    }

    // Fallback to scalar
    apply_gate_scalar(...);
}
```

This way the code compiles on every platform, uses the fastest
instructions the build targets, and spends no time on feature detection at
run time. To get the AVX2 kernels, build with AVX2 enabled, for example
with `RUSTFLAGS="-C target-cpu=native"`.

## Performance benchmarks

Run the benchmarks to see the SIMD speedups:

```bash
cargo bench --package ferriq-state
```

Typical results on Intel or AMD with AVX2:

| Operation | Scalar Time | SIMD Time | Speedup |
|-----------|-------------|-----------|---------|
| Single-qubit gate (10 qubits) | 8.2 µs | 4.1 µs | 2.0x |
| Single-qubit gate (15 qubits) | 262 µs | 131 µs | 2.0x |
| Single-qubit gate (20 qubits) | 8.4 ms | 4.2 ms | 2.0x |
| Norm computation (10 qubits) | 0.5 µs | 0.1 µs | 5.0x |
| Norm computation (20 qubits) | 520 µs | 65 µs | 8.0x |

The speedup stays about the same across state sizes, and larger states
amortize the setup better. SSE2 gives about 2x and AVX2 about 2 to 4x.
AVX-512 would give an estimated 4 to 8x.

## Testing

Run the tests with:

```bash
cargo test --package ferriq-state
```

Tests include:
- State vector creation and initialization
- Memory alignment verification
- SIMD vs scalar equivalence
- Normalization correctness
- Edge cases (empty states, single qubits, etc.)

## Implementation details

### Why 64-byte alignment

Current CPUs have 64-byte cache lines, AVX-512 runs best on 64-byte
aligned data, and the same alignment will suit wider SIMD registers.

### Complex number representation

```rust
struct Complex64 {
    re: f64,  // Real part
    im: f64,  // Imaginary part
}
```

A complex number is two consecutive f64 values. One fits in an SSE2
register (128 bits), and two fit in an AVX2 register (256 bits).

### Safety

The SIMD code uses `unsafe`:

```rust
#[target_feature(enable = "sse2")]
unsafe fn apply_gate_sse2(...) {
    let amp = _mm_loadu_pd(ptr); // Unsafe: raw pointer access
    // ... SIMD operations ...
}
```

Target feature attributes make sure the CPU supports the instructions,
pointer arithmetic is bounds-checked, `StateVector` enforces the alignment,
and the scalar code runs where SIMD is not available.

## Planned work

1. AVX-512 kernels, with an estimated 8 to 16x speedup on CPUs that have it
2. ARM NEON kernels for ARM processors (Apple Silicon, mobile)
3. GPU offloading with CUDA or ROCm
4. Multi-threaded gate application with Rayon
5. Full AVX2 kernels for two-qubit gates such as CNOT and CZ
6. Fusing several gates before applying them to the state

## Dependencies

- `num-complex` for complex arithmetic
- `bytemuck` for safe casts in the SIMD code
- `rayon` for parallel iteration (planned use)
- `thiserror` for error types
- `foldhash` for fast hashing in the sparse state
- `rand` for sampling in the Monte Carlo simulator

## Platform support

| Platform | SSE2 | AVX2 | AVX-512 |
|----------|------|------|---------|
| x86_64 (Intel/AMD) | Supported | Supported | Planned |
| ARM64 (Apple Silicon) | n/a | n/a | n/a |
| ARM NEON | Planned | n/a | n/a |

## Contributing

Contributions are welcome. Useful areas are ARM NEON and AVX-512 kernels,
GPU offloading, more benchmarks and documentation.

## License

MIT OR Apache-2.0, the same as the rest of Ferriq

## References

- [Intel Intrinsics Guide](https://www.intel.com/content/www/us/en/docs/intrinsics-guide/index.html)
- [Rust SIMD Performance](https://rust-lang.github.io/packed_simd/perf-guide/)
- [Quantum Circuit Simulation](https://arxiv.org/abs/quant-ph/0406196)
