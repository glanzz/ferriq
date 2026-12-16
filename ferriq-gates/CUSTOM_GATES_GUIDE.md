# Custom quantum gates

## Overview

This guide covers custom gates in Ferriq: creating them, storing them in a registry, validating them, and combining them.

## Contents

1. [Quick start](#quick-start)
2. [Static custom gates](#static-custom-gates)
3. [Parametric custom gates](#parametric-custom-gates)
4. [Gate registry](#gate-registry)
5. [Gate validation](#gate-validation)
6. [Gate composition](#gate-composition)
7. [More features](#more-features)
8. [Recommendations](#recommendations)
9. [Performance](#performance)

## Quick start

### Creating a custom gate

```rust
use ferriq_gates::custom::CustomGateBuilder;
use num_complex::Complex64;
use std::f64::consts::SQRT_2;

// Create a Hadamard gate
let inv_sqrt2 = 1.0 / SQRT_2;
let hadamard = CustomGateBuilder::new("MyHadamard")
    .matrix_2x2([
        [Complex64::new(inv_sqrt2, 0.0), Complex64::new(inv_sqrt2, 0.0)],
        [Complex64::new(inv_sqrt2, 0.0), Complex64::new(-inv_sqrt2, 0.0)],
    ])
    .description("Custom Hadamard gate")
    .build()
    .expect("Failed to create gate");

println!("Created: {}", hadamard.name());
```

### Using a custom gate in a circuit

```rust
use ferriq_core::circuit_builder::CircuitBuilder;
use std::sync::Arc;

// Create a 3-qubit circuit
let mut builder = CircuitBuilder::<3>::new();
let [q0, q1, q2] = builder.qubits();

// Apply custom gate
let gate = Arc::new(hadamard);
builder.apply_gate(gate, &[q0])?;
```

## Static custom gates

A static gate has a fixed matrix that doesn't change at run time. Use one for an operation that stays the same throughout your program.

### Basic creation

`CustomGateBuilder` creates static gates with chained method calls:

```rust
use ferriq_gates::custom::CustomGateBuilder;
use num_complex::Complex64;

// Single-qubit gate (2x2 matrix)
let x_gate = CustomGateBuilder::new("X")
    .matrix_2x2([
        [Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0)],
        [Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)],
    ])
    .description("Pauli X gate")
    .build()?;

// Two-qubit gate (4x4 matrix)
let cnot_like = CustomGateBuilder::new("CustomCNOT")
    .matrix_4x4([
        [/* 4x4 matrix entries */]
    ])
    .build()?;
```

### Matrix input options

```rust
// Option 1: Flattened vector (row-major order)
let gate1 = CustomGateBuilder::new("G1")
    .num_qubits(1)
    .matrix(vec![
        Complex64::new(a, b), Complex64::new(c, d),
        Complex64::new(e, f), Complex64::new(g, h),
    ])
    .build()?;

// Option 2: 2x2 array (1-qubit)
let gate2 = CustomGateBuilder::new("G2")
    .matrix_2x2([[Complex64::new(a, b), /*...*/]])
    .build()?;

// Option 3: 4x4 array (2-qubit)
let gate3 = CustomGateBuilder::new("G3")
    .matrix_4x4([[Complex64::new(a, b), /*...*/]])
    .build()?;
```

## Parametric custom gates

A parametric gate's matrix depends on parameters, like RX, RY and RZ, but it can be any unitary.

### Creating parametric gates

```rust
use ferriq_gates::custom::ParametricCustomGateBuilder;
use std::f64::consts::PI;

let mut rx_gate = ParametricCustomGateBuilder::new("MyRX", 1)
    .with_parameters(vec!["theta"])
    .with_matrix_fn(|params| {
        let theta = params[0];
        let cos_half = (theta / 2.0).cos();
        let sin_half = (theta / 2.0).sin();
        vec![
            Complex64::new(cos_half, 0.0),
            Complex64::new(0.0, -sin_half),
            Complex64::new(0.0, -sin_half),
            Complex64::new(cos_half, 0.0),
        ]
    })
    .with_initial_params(vec![0.0])
    .build()?;

// Update parameters
rx_gate.set_parameters(vec![PI / 4.0])?;
```

### Gates with several parameters

```rust
let mut su3_gate = ParametricCustomGateBuilder::new("SU3", 1)
    .with_parameters(vec!["theta", "phi", "lambda"])
    .with_matrix_fn(|params| {
        let theta = params[0];
        let phi = params[1];
        let lambda = params[2];
        
        // Compute U3 matrix
        let cos_half = (theta / 2.0).cos();
        let sin_half = (theta / 2.0).sin();
        let exp_i_phi = Complex64::new(phi.cos(), phi.sin());
        let exp_i_lambda = Complex64::new(lambda.cos(), lambda.sin());
        
        vec![
            Complex64::new(cos_half, 0.0),
            -exp_i_lambda * sin_half,
            exp_i_phi * sin_half,
            exp_i_phi * exp_i_lambda * cos_half,
        ]
    })
    .with_initial_params(vec![0.0, 0.0, 0.0])
    .build()?;
```

## Gate registry

`GateRegistry` keeps custom gates in one place, so any part of your application can store and look up gates.

### Basic usage

```rust
use ferriq_gates::gate_registry::GateRegistry;

let mut registry = GateRegistry::new();

// Register gates
registry.register("my_x", x_gate);
registry.register("my_h", hadamard);

// Retrieve gates
if let Some(gate) = registry.get("my_x") {
    println!("Found gate: {}", gate.name());
}

// Check existence
if registry.contains("my_h") {
    println!("Hadamard is registered");
}
```

### More registry operations

```rust
// List all gate names
let names = registry.gate_names();
println!("Registered gates: {:?}", names);

// Get gates for specific qubit count
let single_qubit_gates = registry.gates_for_qubits(1);
let two_qubit_gates = registry.gates_for_qubits(2);

// Get detailed information
let gate_info = registry.list_gates();
for info in gate_info {
    println!("{}: {} qubits, hermitian: {}", 
             info.name, info.num_qubits, info.is_hermitian);
}

// Print formatted table
registry.print_gates();

// Unregister gates
let old_gate = registry.unregister("my_x");

// Clear all
registry.clear();
```

## Gate validation

Every custom gate is validated when it is created, to check that it is a valid quantum operation.

### What is checked

1. Unitarity: U†U = I
2. Dimensions: the matrix must be 2^n × 2^n
3. Values: no NaN or infinite entries
4. Determinant: |det(U)| = 1 for unitary matrices

### Validation options

```rust
// Default validation (tolerance = 1e-10)
let gate = CustomGateBuilder::new("G")
    .matrix_2x2([[/* ... */]])
    .build()?;

// Strict validation
let gate = CustomGateBuilder::new("G")
    .matrix_2x2([[/* ... */]])
    .tolerance(1e-12)
    .build()?;

// Require hermitian property
let observable = CustomGateBuilder::new("Observable")
    .matrix_2x2([[/* ... */]])
    .require_hermitian(true)
    .build()?;
```

### Error handling

```rust
use ferriq_gates::custom::CustomGateError;

match CustomGateBuilder::new("Invalid")
    .matrix_2x2([[/* non-unitary matrix */]])
    .build() {
    Ok(gate) => println!("Gate created: {}", gate.name()),
    Err(CustomGateError::NotUnitary { max_deviation, tolerance }) => {
        eprintln!("Matrix not unitary: {} > {}", max_deviation, tolerance);
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

## Gate composition

Custom gates can be composed, transformed and compared.

### Composition

```rust
// Compose two gates: U · V
let composed = gate_u.compose(&gate_v)?;
assert_eq!(composed.num_qubits(), gate_u.num_qubits());
```

### Adjoint (Hermitian conjugate)

```rust
// Get adjoint gate: U†
let adjoint = gate.adjoint();

// Verify U · U† = I
let identity_check = gate.compose(&adjoint)?;
let fidelity = identity_check.fidelity(&identity_matrix)?;
assert!((fidelity - 1.0).abs() < 1e-10);
```

### Fidelity

```rust
// Compare two gates
let target_matrix = vec![/* target unitary */];
let fidelity = custom_gate.fidelity(&target_matrix)?;

if fidelity > 0.99 {
    println!("Gate has high fidelity with target");
}
```

### Controlled gates

```rust
// Create controlled version automatically
let cx = x_gate.controlled()?;
assert_eq!(cx.num_qubits(), 2);
assert_eq!(cx.name(), "CX");

// Create multiply-controlled gates
let ccx = cx.controlled()?; // CCX (Toffoli)
assert_eq!(ccx.num_qubits(), 3);
```

## More features

### Gate properties

```rust
// Query gate properties
let name = gate.name();
let num_qubits = gate.num_qubits();
let is_unitary = gate.is_unitary();
let is_hermitian = gate.is_hermitian();
let description = gate.description();

// Get matrix representation
if let Some(matrix) = gate.matrix() {
    println!("Matrix has {} elements", matrix.len());
}
```

### Validation module

```rust
use ferriq_gates::custom::validation;

// Check trace preservation
let is_tp = validation::is_trace_preserving(&matrix, 1e-10);

// Validate quantum gate properties
validation::validate_quantum_gate(&matrix, num_qubits, 1e-10)?;

// Check completeness relation for Kraus operators
validation::check_completeness_relation(&kraus_operators, 1e-10)?;
```

### Converting parametric gates to static ones

```rust
// Create static gate from parametric gate with current parameters
let static_gate = parametric_gate.to_static_gate()?;
```

## Recommendations

### 1. Check gates before use

Check that a custom gate does what you expect:

```rust
// Create gate
let gate = CustomGateBuilder::new("MyGate")
    .matrix_2x2([[/* ... */]])
    .build()?;

// Verify it's unitary and hermitian if needed
assert!(gate.is_unitary());
if required_hermitian {
    assert!(gate.is_hermitian());
}
```

### 2. Use descriptive names

```rust
// Good
let toffoli = CustomGateBuilder::new("Toffoli")
    .description("3-qubit controlled-controlled-X gate")
    .matrix_4x4([[/* ... */]])
    .build()?;

// Avoid
let gate = CustomGateBuilder::new("G")
    .matrix_4x4([[/* ... */]])
    .build()?;
```

### 3. Keep reusable gates in a registry

```rust
// Create registry once at startup
let mut gate_registry = GateRegistry::new();

// Register all custom gates
for gate in create_custom_gates() {
    registry.register(gate.name(), gate);
}

// Reuse throughout application
let my_gate = gate_registry.get("my_gate")?;
```

### 4. Use a strict tolerance for critical gates

```rust
// For gates used in error correction or precision measurements
let precise_gate = CustomGateBuilder::new("Precise")
    .matrix_2x2([[/* ... */]])
    .tolerance(1e-14) // Very strict
    .build()?;
```

### 5. Document what each gate is for

```rust
let gate = CustomGateBuilder::new("ApproximateU3")
    .matrix_2x2([[/* ... */]])
    .description("Approximate U3 gate for hardware XYZ rotation block")
    .build()?;
```

## Performance

### 1. Cost of validation

- Single-qubit gates: < 1 microsecond
- Two-qubit gates: ~10 microseconds
- Larger gates: O(2^(3n)) where n is qubit count

In hot code, reuse gates instead of creating them again.

### 2. Matrix representation

```rust
// Store matrices efficiently
let matrix = gate.matrix_vec(); // Zero-copy reference
let matrix_clone = gate.matrix(); // Creates clone (if needed)
```

### 3. Composing gates or computing the matrix ahead of time

```rust
// For frequently composed gates, consider pre-computing
let pre_computed = gate1.compose(&gate2)?;

// vs. composing on demand
for _ in 0..1000000 {
    let result = gate1.compose(&gate2)?;
}
```

### 4. Updating parametric gates

```rust
// Efficient: reuse gate, update parameters
let mut param_gate = ParametricCustomGateBuilder::new("RX", 1)
    .with_parameters(vec!["theta"])
    .with_matrix_fn(/* ... */)
    .build()?;

for angle in angles {
    param_gate.set_parameters(vec![angle])?;
    // Use gate
}

// Inefficient: create new gate each time
for angle in angles {
    let gate = ParametricCustomGateBuilder::new("RX", 1)
        .with_parameters(vec!["theta"])
        .with_matrix_fn(/* ... */)
        .with_initial_params(vec![angle])
        .build()?;
    // Use gate
}
```

## Examples

### Full example: VQE with custom gates

```rust
use ferriq_gates::custom::CustomGateBuilder;
use ferriq_gates::gate_registry::GateRegistry;
use std::sync::Arc;

// Create custom ansatz gates
let mut registry = GateRegistry::new();

// Register all parameterized layers
for layer in 0..num_layers {
    let ansatz_gate = create_ansatz_gate(layer)?;
    registry.register(format!("ansatz_layer_{}", layer), ansatz_gate);
}

// Use in VQE loop
for iteration in 0..num_iterations {
    // Get gates from registry
    let gate = registry.get(&format!("ansatz_layer_0"))?;
    
    // Apply to circuit
    builder.apply_gate(Arc::new(gate), &qubits)?;
}
```

### Custom observable

```rust
// Create a custom observable (must be hermitian)
let custom_observable = CustomGateBuilder::new("CustomObservable")
    .matrix_2x2([
        [Complex64::new(1.0, 0.0), Complex64::new(1.0, 0.0)],
        [Complex64::new(1.0, 0.0), Complex64::new(-1.0, 0.0)],
    ])
    .require_hermitian(true)
    .description("Custom measurement observable")
    .build()?;

assert!(custom_observable.is_hermitian());
```

## Troubleshooting

### "Matrix is not unitary"

Make sure U†U = I within the tolerance:
```rust
// Debug: Check matrix manually
let adjoint = compute_adjoint(my_matrix);
let product = matrix_multiply(&adjoint, my_matrix);
// Should equal identity
```

### "Invalid dimensions"

An n-qubit gate needs a 2^n × 2^n matrix:
- 1-qubit: 2×2 = 4 elements
- 2-qubit: 4×4 = 16 elements
- 3-qubit: 8×8 = 64 elements

### "Matrix contains NaN or infinite values"

Look for:
- Division by zero
- Invalid trigonometric values
- Overflow in calculations

## See also

- [Matrix operations](./src/matrix_ops.rs)
- [Gates and compile-time caching](https://glanzz.github.io/ferriq/guide/gates-caching.html)
- [Building circuits](https://glanzz.github.io/ferriq/guide/circuits.html)
