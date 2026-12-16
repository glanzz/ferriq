---
myst:
  html_meta:
    description: "Runnable Ferriq circuit-tooling examples: ASCII rendering, const-generic and dynamic builders, step debugging, serialization, DAG validation, and parameter tracking."
---

# Circuit tooling

Each example below is a complete program. Paste it into `src/main.rs` after
`cargo add ferriq` and run with `cargo run`. Output shown is from a real run;
run it yourself to see it live.

## ASCII circuit rendering

Renders single-qubit, rotation, two-qubit, and three-qubit gates, plus
custom gates, as ASCII diagrams, including width-adapted and label-free
layouts.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{AsciiConfig, Circuit, DynamicCircuitBuilder, Gate, QubitId};
use ferriq::gates::standard::*;
use std::sync::Arc;

#[derive(Debug)]
struct GroverOracle;
impl Gate for GroverOracle {
    fn name(&self) -> &str {
        "Oracle"
    }
    fn num_qubits(&self) -> usize {
        1
    }
    fn description(&self) -> String {
        "Grover".to_string()
    }
}

fn main() {
    println!("=== ASCII Circuit Renderer Demo ===\n");

    // Single-qubit gates
    println!("1. Single-Qubit Gates:");
    let mut builder = DynamicCircuitBuilder::new(4);
    builder.apply_gate(Arc::new(Hadamard), &[0]).unwrap();
    builder.apply_gate(Arc::new(PauliX), &[1]).unwrap();
    builder.apply_gate(Arc::new(PauliY), &[2]).unwrap();
    builder.apply_gate(Arc::new(PauliZ), &[3]).unwrap();
    builder.apply_gate(Arc::new(SGate), &[0]).unwrap();
    builder.apply_gate(Arc::new(TGate), &[1]).unwrap();
    builder.apply_gate(Arc::new(SXGate), &[2]).unwrap();
    builder.apply_gate(Arc::new(Identity), &[3]).unwrap();
    println!("{}\n", builder.build().to_ascii());

    // Narrow terminal
    println!("2. Narrow Terminal (40 chars):");
    let config = AsciiConfig {
        max_width: 40,
        compact: true,
        ..Default::default()
    };
    let mut builder = DynamicCircuitBuilder::new(2);
    builder.apply_gate(Arc::new(Hadamard), &[0]).unwrap();
    builder
        .apply_gate(Arc::new(RotationX::new(1.234)), &[1])
        .unwrap();
    builder.apply_gate(Arc::new(CNot), &[0, 1]).unwrap();
    println!("{}\n", builder.build().to_ascii_with_config(&config));

    // Custom gates on a Circuit
    println!("3. Custom Gates:");
    let mut circuit = Circuit::new(3);
    circuit
        .add_gate(Arc::new(Hadamard), &[QubitId::new(0)])
        .unwrap();
    circuit
        .add_gate(Arc::new(GroverOracle), &[QubitId::new(0)])
        .unwrap();
    println!("{}\n", circuit.to_ascii());

    // Empty circuit
    println!("4. Empty Circuit:");
    let empty = Circuit::new(2);
    println!("{}", empty.to_ascii());
}
```

```text
=== ASCII Circuit Renderer Demo ===

1. Single-Qubit Gates:
 q0: [H]─[S]───
 q1: [X]─[T]───
 q2: [Y]─[SX]──
 q3: [Z]─[I]───

2. Narrow Terminal (40 chars):
 q0: ────[H]────────●─────
 q1: [RX(1.2340)]───⊕─────

3. Custom Gates:
 q0: [H]─[Oracle]──
 q1: ──────────────
 q2: ──────────────

4. Empty Circuit:
 q0: ────────────────────────────────────────
 q1: ────────────────────────────────────────
```

The full source has 11 numbered demos (rotation gates, two- and three-qubit
gates, a Bell/teleportation-shaped circuit, labels off, a parametric XX gate,
a QFT-like circuit) — see
[`ferriq-core/examples/ascii_circuit.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/ascii_circuit.rs)
for the rest.

## Bloch sphere visualization

Plots single-qubit states — basis states, superpositions, complex-phase
states, and a Z-axis rotation sweep — as coordinates and ASCII-art
projections of the Bloch sphere.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::BlochVector;
use ferriq::Complex64;

fn main() {
    println!("=== Bloch Sphere Visualization Demo ===\n");

    println!("|0⟩ state (north pole):");
    let zero_state = [Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)];
    let bloch = BlochVector::from_state(&zero_state);
    println!("{}", bloch.describe());

    println!("\n|+⟩ = (|0⟩ + |1⟩)/√2 (east pole, +x axis):");
    let plus_state = [
        Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
        Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
    ];
    let bloch = BlochVector::from_state(&plus_state);
    println!("{}", bloch.describe());
    println!("{}", bloch.render_ascii());

    // State evolution: rotation around the Z-axis
    println!("\nState Evolution (rotation around Z-axis):");
    let steps = 4;
    for i in 0..=steps {
        let angle = 2.0 * std::f64::consts::PI * (i as f64) / (steps as f64);
        let state = [
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
            Complex64::new(
                (1.0 / 2.0_f64.sqrt()) * angle.cos(),
                (1.0 / 2.0_f64.sqrt()) * angle.sin(),
            ),
        ];
        let bloch = BlochVector::from_state(&state);
        println!("Step {} (φ = {:.2}π): ({:.3}, {:.3}, {:.3})", i, angle / std::f64::consts::PI, bloch.x, bloch.y, bloch.z);
    }
}
```

```text
=== Bloch Sphere Visualization Demo ===

|0⟩ state (north pole):
Bloch Vector: (0.0000, 0.0000, 1.0000)
Magnitude: 1.0000
Angles: θ=0.0000, φ=0.0000
State: |0⟩ (north pole)

|+⟩ = (|0⟩ + |1⟩)/√2 (east pole, +x axis):
Bloch Vector: (1.0000, 0.0000, 0.0000)
Magnitude: 1.0000
Angles: θ=1.5708, φ=0.0000
State: |+⟩ (east pole)

Bloch Sphere Visualization
State: (1.000, 0.000, 0.000)

Side View (XZ plane):
            |0⟩
            │            
      ······│······      
    ···     │     ···    
  ··        │        ··  
 ··         │         ·· 
 ·          │          · 
────────────┼──────────●─
 ·          │          · 
 ··         │         ·· 
  ··        │        ··  
    ···     │     ···    
      ······│······      
            │            
            |1⟩
|−⟩────────────────────|+⟩

Top View (XY plane):
            |+i⟩
            │            
      ······│······      
    ···     │     ···    
  ··        │        ··  
 ··         │         ·· 
 ·          │          · 
────────────┼──────────●─
 ·          │          · 
 ··         │         ·· 
  ··        │        ··  
    ···     │     ···    
      ······│······      
            │            
            |−i⟩
|−⟩────────────────────|+⟩


State Evolution (rotation around Z-axis):
Step 0 (φ = 0.00π): (1.000, 0.000, 0.000)
Step 1 (φ = 0.50π): (0.000, 1.000, 0.000)
Step 2 (φ = 1.00π): (-1.000, 0.000, 0.000)
Step 3 (φ = 1.50π): (-0.000, -1.000, 0.000)
Step 4 (φ = 2.00π): (1.000, -0.000, 0.000)
```

The full source also covers the `|1⟩`, `|−⟩`, `|+i⟩`, `|−i⟩` poles and an
arbitrary pure state — see
[`ferriq-core/examples/bloch_sphere.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/bloch_sphere.rs).

## Const-generic circuit builder

`CircuitBuilder<N>` checks qubit count at compile time; `DynamicCircuitBuilder`
takes a runtime size. Both build the same Bell and GHZ circuits shown here.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{CircuitBuilder, Gate};
use std::sync::Arc;

#[derive(Debug)]
struct HadamardGate;

impl Gate for HadamardGate {
    fn name(&self) -> &str {
        "H"
    }
    fn num_qubits(&self) -> usize {
        1
    }
    fn is_hermitian(&self) -> bool {
        true
    }
}

#[derive(Debug)]
struct CnotGate;

impl Gate for CnotGate {
    fn name(&self) -> &str {
        "CNOT"
    }
    fn num_qubits(&self) -> usize {
        2
    }
}

fn main() {
    println!("Example 3: Bell State Preparation");
    println!("----------------------------------");
    println!("Creating maximally entangled state: (|00⟩ + |11⟩)/√2\n");

    let mut builder = CircuitBuilder::<2>::new();
    let [q0, q1] = builder.qubits();

    builder
        .apply_gate(Arc::new(HadamardGate), &[q0])
        .unwrap()
        .apply_gate(Arc::new(CnotGate), &[q0, q1])
        .unwrap();

    let circuit = builder.build();
    println!("{}", circuit);
    println!("✓ Bell state circuit created!");
}
```

```text
Example 3: Bell State Preparation
----------------------------------
Creating maximally entangled state: (|00⟩ + |11⟩)/√2

Circuit(2 qubits, 2 operations)
  0: H(q0)
  1: CNOT(q0, q1)

✓ Bell state circuit created!
```

The full source also builds a 3-qubit GHZ state with `CircuitBuilder<3>`, a
runtime-sized circuit with `DynamicCircuitBuilder`, and a parameterized
circuit with per-qubit phase angles — see
[`ferriq-core/examples/circuit_builder.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/circuit_builder.rs).

## Circuit debugger

Steps through a circuit gate by gate, sets breakpoints, records execution
history, and renders the circuit position at each breakpoint.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Circuit, CircuitDebugger, QubitId};
use ferriq::gates::standard::*;
use std::sync::Arc;

fn main() {
    println!("=== Circuit Debugger Demo ===\n");

    let mut circuit = Circuit::new(2);
    circuit
        .add_gate(Arc::new(Hadamard), &[QubitId::new(0)])
        .unwrap();
    circuit
        .add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)])
        .unwrap();

    let mut debugger = CircuitDebugger::new(&circuit);

    debugger.add_breakpoint(1);
    println!("Added breakpoint at step 1");
    println!("Breakpoints: {:?}\n", debugger.breakpoints());

    println!("Continuing execution...");
    if debugger.continue_execution() {
        println!("Hit breakpoint at step {}", debugger.step_number());
        println!("Current gate: {:?}\n", debugger.current_gate_name());
    }

    println!("Continuing to end...");
    debugger.continue_execution();
    println!("Reached end at step {}", debugger.step_number());
}
```

```text
=== Circuit Debugger Demo ===

Added breakpoint at step 1
Breakpoints: [1]

Continuing execution...
Hit breakpoint at step 1
Current gate: Some("CNOT")

Continuing to end...
Reached end at step 2
```

The full source also steps through every gate one at a time, prints the
complete execution trace, and walks a 10-gate circuit with two breakpoints,
rendering the ASCII circuit at each stop — see
[`ferriq-core/examples/circuit_debugger.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/circuit_debugger.rs).

## Circuit serialization and caching

Shows the circuit-inspection API (`num_qubits`, `len`) that's always
available, and what's behind the `ferriq-core` `serialization`/`cache`
Cargo features — those features aren't re-exported by the `ferriq` umbrella
crate, so a plain `cargo add ferriq` can't reach `to_json`, `to_bytes`, or
`cache_key` directly.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::circuit::Circuit;
use ferriq::core::gate::Gate;
use ferriq::core::{QubitId, Result};
use std::sync::Arc;

#[derive(Debug)]
struct HadamardGate;

impl Gate for HadamardGate {
    fn name(&self) -> &str {
        "H"
    }
    fn num_qubits(&self) -> usize {
        1
    }
    fn is_hermitian(&self) -> bool {
        true
    }
}

#[derive(Debug)]
struct CnotGate;

impl Gate for CnotGate {
    fn name(&self) -> &str {
        "CNOT"
    }
    fn num_qubits(&self) -> usize {
        2
    }
}

fn main() -> Result<()> {
    println!("=== Ferriq Circuit Serialization Example ===\n");

    println!("1. Creating a Bell state circuit...");
    let mut circuit = Circuit::new(2);
    let h_gate = Arc::new(HadamardGate);
    let cnot_gate = Arc::new(CnotGate);

    circuit.add_gate(h_gate, &[QubitId::new(0)])?;
    circuit.add_gate(cnot_gate, &[QubitId::new(0), QubitId::new(1)])?;

    println!("   Circuit: {} qubits, {} operations", circuit.num_qubits(), circuit.len());

    println!("\n✓ Serialization example completed successfully!");

    Ok(())
}
```

```text
=== Ferriq Circuit Serialization Example ===

1. Creating a Bell state circuit...
   Circuit: 2 qubits, 2 operations

✓ Serialization example completed successfully!
```

The `ferriq-core` crate (used directly, not through the `ferriq` umbrella
crate) exposes `to_json`/`to_bytes`/`cache_key` behind its own
`serialization` and `cache` features — see
[`ferriq-core/examples/circuit_serialization.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/circuit_serialization.rs)
if you depend on `ferriq-core` directly with those features enabled.

## Circuit validation and DAG analysis

Validates a circuit's dependency graph, checks for cycles, computes circuit
depth, and measures how much of a circuit can run in parallel.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::gate::Gate;
use ferriq::core::{Circuit, QubitId, Result};
use std::sync::Arc;

#[derive(Debug)]
struct HadamardGate;

impl Gate for HadamardGate {
    fn name(&self) -> &str {
        "H"
    }
    fn num_qubits(&self) -> usize {
        1
    }
    fn is_hermitian(&self) -> bool {
        true
    }
}

#[derive(Debug)]
struct CnotGate;

impl Gate for CnotGate {
    fn name(&self) -> &str {
        "CNOT"
    }
    fn num_qubits(&self) -> usize {
        2
    }
}

fn main() -> Result<()> {
    println!("=== Ferriq Circuit Validation Example ===\n");

    let mut circuit = Circuit::new(2);
    let h_gate = Arc::new(HadamardGate);
    let cnot_gate = Arc::new(CnotGate);

    circuit.add_gate(h_gate, &[QubitId::new(0)])?;
    circuit.add_gate(cnot_gate, &[QubitId::new(0), QubitId::new(1)])?;

    match circuit.validate() {
        Ok(()) => println!("✓ Circuit validation passed"),
        Err(e) => println!("✗ Circuit validation failed: {}", e),
    }

    match circuit.compute_depth() {
        Ok(depth) => println!("Circuit depth: {} (considering parallelism)", depth),
        Err(e) => println!("Failed to compute depth: {}", e),
    }

    match circuit.is_acyclic() {
        Ok(true) => println!("✓ Circuit is acyclic (no cycles detected)"),
        Ok(false) => println!("✗ Circuit contains cycles"),
        Err(e) => println!("Failed to check: {}", e),
    }

    Ok(())
}
```

```text
=== Ferriq Circuit Validation Example ===

✓ Circuit validation passed
Circuit depth: 2 (considering parallelism)
✓ Circuit is acyclic (no cycles detected)
```

The full source also runs DAG validation with warnings, parallelism analysis
with per-layer operation counts, a 3-parallel-H-gate circuit, and a fully
sequential circuit for comparison — see
[`ferriq-core/examples/circuit_validation.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/circuit_validation.rs).

## Parameter tracking for VQE and QAOA

`ParameterRegistry` names, freezes, bounds, and bulk-updates the angles in a
variational ansatz, the same values a VQE or QAOA optimizer updates each
iteration.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Parameter, ParameterRegistry};
use std::f64::consts::PI;

fn main() {
    println!("Example 4: Parameter Bounds and Constraints");
    println!("-------------------------------------------");

    let mut registry = ParameterRegistry::new();

    let angle = Parameter::named("rotation_angle", PI)
        .with_bounds(0.0, 2.0 * PI)
        .unwrap();
    let angle_id = registry.add(angle);

    let phase = Parameter::named("phase_shift", 0.0)
        .with_bounds(-PI, PI)
        .unwrap();
    let phase_id = registry.add(phase);

    println!("Attempting valid update:");
    registry
        .get_mut(angle_id)
        .unwrap()
        .set_value(PI / 2.0)
        .unwrap();
    println!("  ✓ rotation_angle updated to {:.3}", registry.get(angle_id).unwrap().value());

    println!("\nAttempting invalid update (out of bounds):");
    let result = registry.get_mut(phase_id).unwrap().set_value(4.0 * PI);
    match result {
        Ok(_) => println!("  Unexpected success"),
        Err(e) => println!("  ✗ Correctly rejected: {}", e),
    }
}
```

```text
Example 4: Parameter Bounds and Constraints
-------------------------------------------
Attempting valid update:
  ✓ rotation_angle updated to 1.571

Attempting invalid update (out of bounds):
  ✗ Correctly rejected: Circuit validation failed: Value 12.566370614359172 outside bounds [-3.141592653589793, 3.141592653589793] for parameter 'phase_shift'
```

The full source also builds a 6-parameter 2-layer VQE ansatz, a 3-round QAOA
beta/gamma parameter set, and demonstrates freezing selected parameters
during optimization — see
[`ferriq-core/examples/parameter_tracking.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-core/examples/parameter_tracking.rs).
