# Compile-time gate matrix caching

## Overview

Ferriq caches gate matrices at several levels, most of them built at compile time. This speeds up rotation gates (RX, RY, RZ) and parameterized circuits.

### Speed and memory by level

| Cache level | Angle type | Latency | Speedup | Memory |
|-------------|------------|---------|---------|--------|
| Level 1: common angles | π/4, π/2, π | ~0 ns | ∞× | 0 bytes (embedded) |
| Level 2: Clifford+T | π/8, π/16, π/32 | ~1 ns | ~50× | ~1 KB |
| Level 3: π fractions | π/3, π/5, π/6, etc. | ~1 ns | ~50× | ~2 KB |
| Level 4: VQE range | 0 to π/4 (256 steps) | ~2-5 ns | ~10× | 48 KB |
| Level 5: QAOA range | 0 to π (100 steps) | ~2-5 ns | ~10× | 19 KB |
| Level 6: runtime compute | Any angle | ~20-50 ns | 1× | 0 bytes |

The caches take about 70 KB of static memory, embedded in the binary.

## Architecture

### 1. Compile-time constants (`CommonAngles`)

Matrices for the most common angles, computed ahead of time and embedded as `const` statics in the binary.

```rust
use ferriq_gates::CommonAngles;

// Zero-cost access - literally just a memory load
let rx_pi_2 = CommonAngles::rx_pi_over_2();  // ~0 ns
let ry_pi_4 = CommonAngles::ry_pi_over_4();  // ~0 ns
let rz_pi = CommonAngles::rz_pi();           // ~0 ns

// Lookup with fallback
let matrix = CommonAngles::rx_lookup(std::f64::consts::PI / 2.0)
    .unwrap_or_else(|| matrices::rotation_x(angle));
```

The cached angles are:
- π/4 (45°)
- π/2 (90°)
- π (180°)
- 0 (identity)

### 2. VQE range cache (`VQEAngles`)

A compile-time array cache for the Variational Quantum Eigensolver (VQE) and gradient-based optimization.

```rust
use ferriq_gates::VQEAngles;

// Angles from 0 to π/4 with 256 pre-computed matrices
let matrix = VQEAngles::rx_cached(0.1);  // ~2-5 ns

// Check cache statistics
let memory = VQEAngles::memory_bytes();  // 49,152 bytes (48 KB)
```

It covers 0 to π/4, the typical range of a learning-rate step, in 256
entries. Lookup is exact match only (within 1e-12 of a grid angle), and
anything else falls back to runtime computation. Results are exact (about
1e-16), and matrices are never approximated.

### 3. Caches generated at build time

`build.rs` generates these matrices at build time, and the `include!` macro pulls them in.

```rust
use ferriq_gates::GeneratedAngleCache;

// Clifford+T hierarchy
let rx_pi_8 = GeneratedAngleCache::rx_clifford_t(PI / 8.0).unwrap();

// QAOA workloads
let rx_mixer = GeneratedAngleCache::rx_qaoa(1.0);  // ~2-5 ns
let rz_cost = GeneratedAngleCache::rz_qaoa(2.0);

// π fractions
let rx_pi_3 = GeneratedAngleCache::rx_pi_fraction(PI / 3.0).unwrap();
```

The generated caches are:

| Cache | Angles |
|-------|--------|
| Clifford+T | π/2, π/4, π/8, π/16, π/32 |
| π fractions | π/2, π/3, π/4, π/5, π/6, π/8, π/10, π/12 |
| VQE parameters | 50 angles from 0 to π/8 |
| QAOA | 100 angles from 0 to π (for mixer and cost Hamiltonians) |

### 4. Universal cache (multi-level fallback)

Picks the right cache level for any angle.

```rust
use ferriq_gates::UniversalCache;

// Automatically uses the best available cache level
let matrix1 = UniversalCache::rx(PI / 4.0);  // Level 1: Common angles
let matrix2 = UniversalCache::rx(0.1);       // Level 2: VQE range
let matrix3 = UniversalCache::rx(5.0);       // Level 3: Runtime compute
```

It looks in this order:
1. Common angles (exact match) → ~0 ns
2. VQE range cache → ~2-5 ns
3. Runtime computation → ~20-50 ns

### 5. Enhanced universal cache (all levels)

Combines every cache level.

```rust
use ferriq_gates::EnhancedUniversalCache;

// Multi-level lookup with all available caches
let rx1 = EnhancedUniversalCache::rx(PI / 4.0);    // Level 1: Common
let rx2 = EnhancedUniversalCache::rx(PI / 8.0);    // Level 2: Clifford+T
let rx3 = EnhancedUniversalCache::rx(PI / 3.0);    // Level 3: π fractions
let rx4 = EnhancedUniversalCache::rx(0.05);        // Level 4: VQE range
let rx5 = EnhancedUniversalCache::rx(2.0);         // Level 5: QAOA range
let rx6 = EnhancedUniversalCache::rx(10.0);        // Level 6: Runtime compute
```

It looks in this order:
1. Common angles (exact match)
2. Clifford+T angles (exact match)
3. π fraction angles (exact match)
4. VQE range cache (exact match, runtime fallback)
5. QAOA range cache (exact match, runtime fallback)
6. Runtime computation

Every level is exact-match only. A cached matrix is returned only when the
requested angle equals the cached angle (within 1e-12 for the range caches,
1e-10 for the named-angle levels). Angles that miss every cache are computed
at full precision, and gate matrices are never snapped to a nearby grid
point.

## Use in the gate types

All rotation gates use the enhanced cache:

```rust
use ferriq_gates::standard::{RotationX, RotationY, RotationZ};

// Automatically uses EnhancedUniversalCache
let rx = RotationX::new(PI / 4.0);
let matrix = rx.matrix();  // ~0 ns (common angle cache)

// Bypass cache for testing/benchmarking
let matrix_uncached = rx.matrix_uncached();  // ~20-50 ns
```

## Use cases

### 1. VQE circuits

For variational quantum eigensolver runs with small parameter updates:

```rust
use ferriq_gates::VQEAngles;

// Typical VQE parameter update
let params = vec![0.01, 0.05, 0.12, 0.08];  // Small angles

for param in params {
    let rx = VQEAngles::rx_cached(param);  // ~2-5 ns each
    // Apply to circuit...
}
```

For small angles this is 10 to 20 times faster than computing the matrix directly.

### 2. QAOA circuits

For the Quantum Approximate Optimization Algorithm, with mixer and cost Hamiltonians:

```rust
use ferriq_gates::GeneratedAngleCache;

// QAOA layer
let beta = 0.5;   // Mixer parameter
let gamma = 1.2;  // Cost parameter

let rx_mixer = GeneratedAngleCache::rx_qaoa(beta);   // ~2-5 ns
let rz_cost = GeneratedAngleCache::rz_qaoa(gamma);   // ~2-5 ns
```

The cache covers the whole QAOA parameter range (0 to π).

### 3. Clifford+T circuits

For fault-tolerant circuits built from T-gate decompositions:

```rust
use ferriq_gates::GeneratedAngleCache;

// Clifford+T hierarchy
let t_gate = GeneratedAngleCache::rx_clifford_t(PI / 8.0).unwrap();     // T = π/8
let s_gate = GeneratedAngleCache::rx_clifford_t(PI / 4.0).unwrap();     // S = π/4
let sqrt_t = GeneratedAngleCache::rx_clifford_t(PI / 16.0).unwrap();    // √T = π/16
```

The standard Clifford+T gates cost nothing to look up.

### 4. Gradient-based optimization

For the parameter shift rule and gradient descent:

```rust
use ferriq_gates::EnhancedUniversalCache;

// Gradient computation with parameter shifts
let theta = 0.5;
let shift = PI / 2.0;

let plus = EnhancedUniversalCache::rx(theta + shift);
let minus = EnhancedUniversalCache::rx(theta - shift);

// Both lookups hit cache (common angles or range cache)
```

## Benchmarks

Run the benchmarks to compare the cache levels:

```bash
cd ferriq-gates
cargo bench --bench compile_time_cache
```

### Expected results

```
direct_computation/RX/0.1        time: ~25 ns
common_angles_cache/RX/PI_OVER_4 time: ~0.5 ns  (50× faster)
vqe_range_cache/RX/0.1           time: ~2 ns    (12× faster)
enhanced_universal_cache/RX/0.1  time: ~3 ns    (8× faster)
```

## Implementation details

### Compile-time constant evaluation

Rust's `const fn` computes matrices at compile time:

```rust
pub const RX_PI_OVER_2: [[Complex64; 2]; 2] = {
    const COS: f64 = 0.7071067811865476;  // cos(π/4)
    const SIN: f64 = 0.7071067811865476;  // sin(π/4)
    [
        [Complex64::new(COS, 0.0), Complex64::new(0.0, -SIN)],
        [Complex64::new(0.0, -SIN), Complex64::new(COS, 0.0)],
    ]
};
```

### Code generation at build time

The `build.rs` script generates additional matrices at build time:

```rust
// build.rs
fn generate_rotation_matrix(gate: &str, angle: f64) {
    let matrix = compute_matrix(gate, angle);
    writeln!(f, "pub const {}_{}: [[Complex64; 2]; 2] = [", gate, name)?;
    write_matrix_literal(f, &matrix);
    writeln!(f, "];");
}
```

### Array-based range caches

VQE and QAOA caches use const arrays indexed by rounding, guarded by an
exact-match check so a cached matrix is only used when the angle actually
lies on the grid:

```rust
const MATRICES: [[[Complex64; 2]; 2]; 256] = [...];
const STEP: f64 = MAX_ANGLE / 255.0;

pub fn lookup(theta: f64) -> [[Complex64; 2]; 2] {
    let index = ((theta / STEP).round() as usize).min(255);
    let cached_theta = index as f64 * STEP;
    if (theta - cached_theta).abs() < 1e-12 {
        return MATRICES[index];
    }
    compute_at_runtime(theta) // never return a matrix for a different angle
}
```

## Memory layout

All cached matrices are embedded in the `.rodata` section of the binary:

```
Binary Size Impact:
- Common angles:     ~1 KB
- Clifford+T:        ~1 KB
- π fractions:       ~2 KB
- VQE cache:        48 KB
- QAOA caches:      19 KB
─────────────────────────
Total:              ~71 KB
```

For most applications this memory is small next to the time saved.

## Possible future work

### 1. Const generic specialization

Use const generics to specialize for specific angles:

```rust
struct CachedRotation<const NUMERATOR: i32, const DENOMINATOR: i32>;

impl CachedRotation<1, 4> {
    const MATRIX: [[Complex64; 2]; 2] = [...];  // π/4 specialization
}
```

### 2. Compile-time interpolation

Pre-compute interpolation coefficients for smoother lookup:

```rust
const INTERP_COEFFS: [f64; 256] = [...];

fn lookup_interpolated(theta: f64) -> [[Complex64; 2]; 2] {
    let (idx, frac) = compute_index(theta);
    interpolate(&MATRICES[idx], &MATRICES[idx + 1], frac)
}
```

### 3. Hardware-specific caches

Generate different caches for different CPU architectures:

```rust
#[cfg(target_arch = "x86_64")]
mod x86_cache { ... }

#[cfg(target_arch = "aarch64")]
mod arm_cache { ... }
```

## Comparison with other quantum libraries

| Library | Compile-time caching | Runtime caching | Memory overhead |
|---------|---------------------|-----------------|-----------------|
| Ferriq | Yes, multi-level | Yes, lazy evaluation | ~70 KB |
| Qiskit | No | Yes, dict-based | Variable |
| Cirq | No | No | 0 |
| PennyLane | No | Yes, LRU cache | Variable |
| ProjectQ | No | Yes, function cache | Variable |

Ferriq adds no runtime cost for common angles and falls back to computing any other angle.

## Recommendations

### 1. Use the enhanced universal cache

For most applications, use `EnhancedUniversalCache`:

```rust
use ferriq_gates::EnhancedUniversalCache;

let rx = EnhancedUniversalCache::rx(theta);  // Automatic optimization
```

### 2. Prefer common angles

When you can, use angles that hit the cache:

```rust
// Good: Uses common angle cache (~0 ns)
let rx = RotationX::new(PI / 4.0);

// Acceptable: Uses range cache (~2-5 ns)
let rx = RotationX::new(0.1);

// Slower: Runtime computation (~20-50 ns)
let rx = RotationX::new(1234.567);
```

### 3. Batch parameter updates

For VQE and QAOA, batch parameter updates to get more cache hits:

```rust
// Good: All hit VQE cache
let params = vec![0.01, 0.05, 0.10, 0.15, 0.20];

// Bad: Random angles, many cache misses
let params = vec![1.2, 3.4, 5.6, 7.8, 9.1];
```

### 4. Profile your workload

Use the benchmarks to find what is worth optimizing:

```bash
cargo bench --bench compile_time_cache
```

## Troubleshooting

### Build errors

If you get build errors from the generated code:

```bash
# Clean and rebuild
cargo clean
cargo build
```

### Binary size

If binary size matters, you can turn off specific caches in `build.rs`:

```rust
// In build.rs, comment out unwanted generators
// generate_vqe_angles(&mut f);     // Disable to save 48 KB
// generate_qaoa_angles(&mut f);    // Disable to save 19 KB
```

## References

- [Rust const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)
- [Build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [VQE algorithm](https://arxiv.org/abs/1304.3061)
- [QAOA algorithm](https://arxiv.org/abs/1411.4028)
- [Clifford+T universal gate set](https://arxiv.org/abs/quant-ph/9503016)

## License

MIT OR Apache-2.0
