---
myst:
  html_meta:
    description: "Ferriq's gate library and compile-time gate matrix caching: multi-level caches give rotation gates matrix access in about 0 to 5 ns, with exact results."
---

# Gates and compile-time caching

`ferriq-gates` has the standard gate library, SIMD kernels, and a
multi-level compile-time cache of gate matrices for rotation gates.

## The gate library

Every standard gate is a zero-sized (or angle-carrying) struct implementing
the `Gate` trait from `ferriq-core`:

```rust
use ferriq::prelude::*; // pulls in ferriq_gates::standard::*

let mut circuit = Circuit::new(2);
circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)])?;
circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)])?;
# Ok::<(), ferriq::QuantumError>(())
```

To add a custom gate, implement the `Gate` trait and pass an `Arc` of your
type anywhere a standard gate goes. The full walkthrough is in
[CUSTOM_GATES_GUIDE.md](https://github.com/glanzz/ferriq/blob/main/ferriq-gates/CUSTOM_GATES_GUIDE.md)
and [Custom gate construction](../examples/gates-compiler.md#custom-gate-construction).

## Compile-time matrix caching

Rotation gates (RX, RY, RZ) make up most of a variational workload.
Computing a 2×2 unitary from `sin` and `cos` on every call repeats work for
angles that come up again and again, so Ferriq computes the matrices for
common angles at compile time and embeds them in the binary:

| Cache level | Coverage | Access time | Memory |
|-------------|----------|-------------|--------|
| 1 | Common angles (π/4, π/2, π) | ~0 ns | 0 bytes |
| 2 | Clifford+T (π/8, π/16, π/32) | ~1 ns | ~1 KB |
| 3 | π fractions (π/3, π/5, π/6, ...) | ~1 ns | ~2 KB |
| 4 | VQE range (0 to π/4, 256 steps) | ~2-5 ns | 48 KB |
| 5 | QAOA range (0 to π, 100 steps) | ~2-5 ns | 19 KB |
| 6 | Runtime compute (any angle) | ~20-50 ns | 0 bytes |

The tables take about 70 KB of static memory in the binary.

```rust
use ferriq::gates::RotationX;
use std::f64::consts::PI;

// Picks the cache level for each angle
let rx1 = RotationX::new(PI / 4.0); // ~0 ns   (common-angle cache)
let rx2 = RotationX::new(0.1);      // ~2-5 ns (VQE range cache)
let rx3 = RotationX::new(10.0);     // ~20-50 ns (runtime fallback)
```

```{important}
Every cache level is exact-match only. A cached matrix is returned only
when the requested angle equals the cached angle to within 1e-12. Any other angle falls through to full-precision runtime
computation. Gate matrices are never approximated or snapped to a grid.
```

The full design document is
[COMPILE_TIME_CACHING.md](https://github.com/glanzz/ferriq/blob/main/ferriq-gates/COMPILE_TIME_CACHING.md),
and
[Lookup tables for small-angle rotations](../examples/gates-compiler.md#lookup-tables-for-small-angle-rotations)
demonstrates the lookup tables directly.

## Procedural macros

`ferriq-macros` generates the compile-time lookup tables and other
boilerplate. It is internal, and you should never need to depend on it
directly.
