# ferriq-compiler

Circuit optimization passes for the Ferriq quantum simulator.

## Overview

`ferriq-compiler` has optimization passes that rewrite a circuit into a cheaper one with the same result. The main goal is fewer gates and less depth.

## Features

### Gate fusion

Gate fusion combines adjacent single-qubit gates on the same qubit into one gate. The circuit gets shallower, the simulator does one matrix multiply in place of several, and the smaller circuit is easier to reason about and optimize further.

#### How it works

When multiple single-qubit gates act on the same qubit sequentially, they can be combined by multiplying their unitary matrices:

```
|ψ⟩ → U₃(U₂(U₁|ψ⟩)) = (U₃·U₂·U₁)|ψ⟩
```

The fused gate's matrix is the product of the individual gate matrices, applied in reverse order (rightmost gate is applied first).

#### Example

```rust
use ferriq_compiler::fusion::fuse_single_qubit_gates;
use ferriq_core::{Circuit, QubitId};
use ferriq_gates::standard::{Hadamard, PauliX, TGate};
use std::sync::Arc;

// Create a circuit with multiple single-qubit gates
let mut circuit = Circuit::new(1);
let q0 = QubitId::new(0);

circuit.add_gate(Arc::new(Hadamard) as Arc<dyn Gate>, &[q0]).unwrap();
circuit.add_gate(Arc::new(TGate) as Arc<dyn Gate>, &[q0]).unwrap();
circuit.add_gate(Arc::new(PauliX) as Arc<dyn Gate>, &[q0]).unwrap();

// Apply fusion optimization
let optimized = fuse_single_qubit_gates(&circuit, None).unwrap();

// Original: 3 operations
// Optimized: 1 fused operation
assert!(optimized.len() < circuit.len());
```

#### Configuration

The fusion pass can be customized via `FusionConfig`:

```rust
use ferriq_compiler::fusion::{fuse_single_qubit_gates, FusionConfig};

let config = FusionConfig {
    // Minimum gates required to form a fusion chain
    min_fusion_size: 2,

    // Automatically eliminate identity gates
    eliminate_identity: true,

    // Epsilon for identity detection
    identity_epsilon: 1e-10,

    // Optional limit on fusion chain length
    max_fusion_size: Some(10),
};

let optimized = fuse_single_qubit_gates(&circuit, Some(config)).unwrap();
```

#### Details

1. Gate sequences that multiply to the identity (for example X·X or H·H) are removed.
2. Rotation gates (RX, RY, RZ) and phase gates can be fused.
3. A two-qubit gate ends a fusion chain, so circuits that mix single- and two-qubit gates come out right.
4. Minimum and maximum fusion sizes are configurable, to trade optimization against the size of the fused gate.
5. The optimized circuit is mathematically equivalent to the original.

#### Performance

For circuits with many single-qubit gates, fusion typically removes 50 to 80% of the gates and makes simulation 2 to 5 times faster. The fusion analysis is O(n) in circuit size.

Benchmark results on a typical development machine:

```
gate_fusion/fuseable/10q_20g_total200
                        time:   [4.2 µs 4.3 µs 4.4 µs]

gate_fusion/fuseable/50q_50g_total2500
                        time:   [48 µs 49 µs 50 µs]

matrix_mult_2x2        time:   [8.5 ns 8.6 ns 8.7 ns]
```

#### Limitations

1. Only single-qubit gates are fused for now. Two-qubit gate fusion is planned.
2. Only adjacent gates on the same qubit are fused. Gates separated by other operations, even on different qubits, are not.
3. Custom gates without a matrix cannot be fused.

## Architecture

### Matrix utilities (`matrix_utils.rs`)

2×2 complex matrix operations:

- `multiply_2x2`: Matrix multiplication for gate composition
- `is_identity`: Identity detection with configurable epsilon
- `matrices_approx_eq`: Approximate equality for floating-point matrices
- `frobenius_norm`: Matrix norm computation

### Fusion analysis (`fusion.rs`)

The gate fusion pass itself:

- `FusedGate`: Represents a composite gate from multiple single-qubit gates
- `find_fusion_chains`: Analyzes circuits to identify fusion opportunities
- `fuse_gates`: Composes gate matrices into a single fused gate
- `fuse_single_qubit_gates`: Main entry point for the optimization pass

## Testing

The tests cover:

- Basic gate fusion (Clifford gates, rotation gates)
- Identity elimination (self-inverse gates)
- Mixed circuits (single and two-qubit gates)
- Edge cases (empty circuits, single gates)
- Configuration options (min/max sizes, identity elimination)

Run tests:

```bash
cargo test --package ferriq-compiler
```

## Benchmarking

Benchmarks measure what fusion costs and how much it removes:

```bash
cargo bench --package ferriq-compiler
```

Benchmarks include:

- Various circuit sizes (5-50 qubits)
- Different gate densities (10-50 gates per qubit)
- Rotation-heavy circuits
- Mixed single/two-qubit circuits
- Overhead analysis

## Examples

[`examples/gate_fusion.rs`](examples/gate_fusion.rs) has usage examples:

```bash
cargo run --package ferriq-compiler --example gate_fusion
```

It covers:

1. Simple fusion of Clifford gates
2. Fusion of parameterized rotation gates
3. Mixed circuits with two-qubit gates
4. Identity elimination
5. Custom fusion configurations

## Planned work

1. Two-qubit gate fusion, for sequences like CX-CX or CZ-CZ
2. Peephole rewrites based on patterns (for example H-X-H → Z)
3. Fusion across commuting gates, by reordering them first
4. Compilation to the native gate sets of specific hardware
5. Decomposing fused gates into native hardware operations

## Contributing

Contributions are welcome. Useful areas are new optimization passes, speed, better fusion heuristics, hardware-specific optimizations, documentation and examples.

## License

MIT OR Apache-2.0, the same as the rest of Ferriq
