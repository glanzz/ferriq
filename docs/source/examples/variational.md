---
myst:
  html_meta:
    description: "Runnable Ferriq variational algorithm examples: VQE for H2, QAOA MaxCut and number partitioning, optimizer comparisons, gradient fallback, and convergence monitoring."
---

# Variational algorithms

Each example below is a complete program. Paste it into `src/main.rs` after
`cargo add ferriq` and run with `cargo run --release` (these circuits run
dozens to hundreds of optimization iterations, so a release build matters).
Energies and iteration counts below are from one real run; gradient-based
optimizers are deterministic given the same starting parameters, so re-running
should reproduce the same numbers.

## VQE for the H2 molecule

Optimizes a 4-parameter hardware-efficient ansatz against a simplified H2
Hamiltonian, comparing adaptive gradient descent against Adam.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::{CNot, RotationY};
use ferriq::sim::gradient::{AdamConfig, AdamOptimizer, VQEConfig, VQEOptimizer};
use ferriq::sim::Simulator;
use ferriq::state::observable::{PauliObservable, PauliString};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("VQE: H2 Molecule Ground State Energy\n");
    println!("=====================================\n");

    let num_qubits = 2;
    let simulator = Simulator::new(Default::default());

    // H2 molecule Hamiltonian (simplified, at equilibrium bond length)
    // H = -1.0523*I - 0.3979*Z0 - 0.3979*Z1 - 0.0112*Z0Z1 + 0.1809*X0X1
    // We'll optimize the X0X1 term component
    let observable = PauliObservable::from_pauli_string(PauliString::from_str("XX")?, -0.1809);

    // VQE ansatz: Hardware-efficient ansatz
    // RY(θ0) ⊗ RY(θ1) - CNOT(0,1) - RY(θ2) ⊗ RY(θ3)
    let circuit_builder = |params: &[f64]| {
        let mut circuit = Circuit::new(num_qubits);
        circuit.add_gate(Arc::new(RotationY::new(params[0])), &[QubitId::new(0)]).unwrap();
        circuit.add_gate(Arc::new(RotationY::new(params[1])), &[QubitId::new(1)]).unwrap();
        circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)]).unwrap();
        circuit.add_gate(Arc::new(RotationY::new(params[2])), &[QubitId::new(0)]).unwrap();
        circuit.add_gate(Arc::new(RotationY::new(params[3])), &[QubitId::new(1)]).unwrap();
        circuit
    };

    let initial_params = vec![0.5, 0.3, -0.2, 0.7];

    let config = VQEConfig {
        max_iterations: 100,
        learning_rate: 0.1,
        adaptive_learning_rate: true,
        energy_tolerance: 1e-6,
        gradient_tolerance: 1e-6,
        ..Default::default()
    };
    let mut optimizer = VQEOptimizer::new(circuit_builder, config);
    let result = optimizer.optimize(&simulator, &observable, &initial_params)?;

    println!("Initial energy:  {:.8}", result.history[0].energy);
    println!("Final energy:    {:.8}", result.energy);
    println!("Iterations:      {}", result.num_iterations);
    println!("Converged:       {}", result.converged());

    let adam_config = AdamConfig {
        learning_rate: 0.1,
        max_iterations: 100,
        energy_tolerance: 1e-6,
        gradient_tolerance: 1e-6,
        ..Default::default()
    };
    let mut adam_optimizer = AdamOptimizer::new(circuit_builder, adam_config);
    let adam_result = adam_optimizer.optimize(&simulator, &observable, &initial_params)?;

    println!("\nAdam final energy: {:.8} ({} iterations)", adam_result.energy, adam_result.num_iterations);

    Ok(())
}
```

```text
VQE: H2 Molecule Ground State Energy

=====================================

Initial energy:  -0.03576361
Final energy:    -0.17912697
Iterations:      100
Converged:       false

Adam final energy: -0.18087753 (69 iterations)
```

The full source runs both optimizers to completion, prints the optimal angles
and the first 10 steps of the optimization trajectory, and compares wall-clock
time between the two methods — see
[`ferriq-sim/examples/vqe_h2_molecule.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-sim/examples/vqe_h2_molecule.rs).
Adam converges (69 iterations, energy tolerance met) while adaptive gradient
descent runs the full 100-iteration budget without crossing the convergence
threshold, landing close behind at -0.179 vs. -0.181.

## QAOA for MaxCut

Solves MaxCut on a 3-node triangle graph with 2 QAOA layers, comparing
simultaneous parameter optimization, layer-wise optimization, and Adam.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::{CNot, Hadamard, RotationX, RotationZ};
use ferriq::sim::gradient::{AdamConfig, AdamOptimizer, QAOAConfig, QAOAOptimizer};
use ferriq::sim::Simulator;
use ferriq::state::observable::{PauliObservable, PauliString};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("QAOA: MaxCut Problem\n");

    // Triangle graph: edges (0,1), (1,2), (0,2)
    let num_qubits = 3;
    let simulator = Simulator::new(Default::default());

    let observable = {
        let mut obs = PauliObservable::from_pauli_string(PauliString::from_str("ZZI")?, 0.5);
        obs.add_term(PauliString::from_str("IZZ")?, 0.5);
        obs.add_term(PauliString::from_str("ZIZ")?, 0.5);
        obs
    };

    let num_layers = 2;
    let circuit_builder = move |params: &[f64]| {
        let mut circuit = Circuit::new(num_qubits);
        for i in 0..num_qubits {
            circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(i)]).unwrap();
        }
        for layer in 0..num_layers {
            let gamma = params[2 * layer];
            let beta = params[2 * layer + 1];
            for &(a, b) in &[(0, 1), (1, 2), (0, 2)] {
                circuit.add_gate(Arc::new(CNot), &[QubitId::new(a), QubitId::new(b)]).unwrap();
                circuit.add_gate(Arc::new(RotationZ::new(2.0 * gamma)), &[QubitId::new(b)]).unwrap();
                circuit.add_gate(Arc::new(CNot), &[QubitId::new(a), QubitId::new(b)]).unwrap();
            }
            for i in 0..num_qubits {
                circuit.add_gate(Arc::new(RotationX::new(2.0 * beta)), &[QubitId::new(i)]).unwrap();
            }
        }
        circuit
    };

    let initial_params = vec![0.1, 0.3, 0.2, 0.4];

    let config = QAOAConfig {
        num_layers,
        max_iterations: 100,
        gamma_learning_rate: 0.1,
        beta_learning_rate: 0.1,
        layer_wise: false,
        ..Default::default()
    };
    let mut optimizer = QAOAOptimizer::new(circuit_builder, config);
    let result = optimizer.optimize(&simulator, &observable, &initial_params)?;

    println!("Simultaneous optimization:");
    println!("  Final cost: {:.8} ({} iterations)", result.energy, result.num_iterations);

    let adam_config = AdamConfig {
        learning_rate: 0.1,
        max_iterations: 100,
        ..Default::default()
    };
    let mut adam_optimizer = AdamOptimizer::new(circuit_builder, adam_config);
    let adam_result = adam_optimizer.optimize(&simulator, &observable, &initial_params)?;

    println!("\nAdam optimization:");
    println!("  Final cost: {:.8} ({} iterations)", adam_result.energy, adam_result.num_iterations);
    println!("\nOptimal cut for a triangle is 2 of 3 edges.");

    Ok(())
}
```

```text
QAOA: MaxCut Problem

Simultaneous optimization:
  Final cost: -0.49990620 (100 iterations)

Adam optimization:
  Final cost: -0.49998016 (86 iterations)

Optimal cut for a triangle is 2 of 3 edges.
```

The full source also runs layer-wise optimization (slower to converge here —
200 iterations, final cost -0.187), prints the optimal gamma/beta angles per
layer, and lists every measurement outcome above 5% probability — see
[`ferriq-sim/examples/qaoa_maxcut.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-sim/examples/qaoa_maxcut.rs).
A triangle's maximum cut is 2 of its 3 edges; both simultaneous and Adam
optimization land within 0.0001 of the -0.5 cost that represents that optimum.

## QAOA across problems and graph topologies

Runs MaxCut on four graph shapes (triangle, cycle, star, grid), compares four
mixer strategies, solves a 6-number partitioning problem, sweeps QAOA depth
from p=1 to p=4, and optimizes a custom hand-built Hamiltonian.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::sim::gradient::{AdamConfig, AdamOptimizer};
use ferriq::sim::qaoa::{random_initial_parameters, Graph, MixerType, ProblemType, QAOACircuitBuilder};
use ferriq::sim::Simulator;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Graph topologies:\n");

    for (graph, name, depth) in [
        (Graph::complete(3), "Triangle", 2),
        (Graph::cycle(4), "Cycle-4", 2),
        (Graph::star(5), "Star-5", 2),
        (Graph::grid(2, 3), "Grid-2x3", 3),
    ] {
        let builder = QAOACircuitBuilder::new(ProblemType::MaxCut(graph.clone()), MixerType::StandardX, depth);
        let simulator = Simulator::new(Default::default());
        let observable = builder.cost_observable()?;
        let initial_params = random_initial_parameters(depth, Some(42));

        let adam_config = AdamConfig { learning_rate: 0.1, max_iterations: 30, ..Default::default() };
        let mut optimizer = AdamOptimizer::new(
            |p| builder.build(p).expect("QAOA circuit construction failed"),
            adam_config,
        );
        let result = optimizer.optimize(&simulator, &observable, &initial_params)?;

        println!("{}: {} vertices, {} edges, final cost {:.4}", name, graph.num_vertices, graph.num_edges(), result.energy);
    }

    // Number partitioning: split [3, 1, 1, 2, 2, 1] into two equal-sum halves
    let numbers = vec![3.0, 1.0, 1.0, 2.0, 2.0, 1.0];
    let builder = QAOACircuitBuilder::new(ProblemType::NumberPartitioning(numbers.clone()), MixerType::StandardX, 3);
    let simulator = Simulator::new(Default::default());
    let observable = builder.cost_observable()?;
    let initial_params = random_initial_parameters(3, Some(42));

    let adam_config = AdamConfig { learning_rate: 0.05, max_iterations: 50, ..Default::default() };
    let mut optimizer = AdamOptimizer::new(
        |p| builder.build(p).expect("QAOA circuit construction failed"),
        adam_config,
    );
    let result = optimizer.optimize(&simulator, &observable, &initial_params)?;

    println!("\nNumber partitioning {:?}: final cost {:.4}", numbers, result.energy);

    Ok(())
}
```

```text
Graph topologies:

Triangle: 3 vertices, 3 edges, final cost -0.9762
Cycle-4: 4 vertices, 4 edges, final cost -3.9544
Star-5: 5 vertices, 4 edges, final cost -3.8446
Grid-2x3: 6 vertices, 7 edges, final cost -4.8581

Number partitioning [3.0, 1.0, 1.0, 2.0, 2.0, 1.0]: final cost 6.5737
```

The full source also compares four mixer strategies (standard X, standard Y,
XY, and ring) on the cycle graph, sweeps QAOA depth p=1 through p=4 on a
4-node complete graph (cost improves from -1.33 at p=1 to -1.99 at p=2, then
plateaus), and builds a custom 3-qubit Hamiltonian from hand-specified Pauli
terms — see
[`ferriq-sim/examples/qaoa_comprehensive.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-sim/examples/qaoa_comprehensive.rs).
The number-partitioning run above did not converge in 50 iterations (best
split found: {2,8} vs. the true optimum {4.5,4.5}), which the full source
output reports directly — a reminder that the optimizer finds a local, not
necessarily global, optimum.

## Comparing optimizers on a fixed VQE problem

Runs the same 2-qubit VQE ansatz and starting point through four optimizers —
plain gradient descent, adaptive-learning-rate VQE, momentum, and Adam — so
their convergence behavior is directly comparable.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::{CNot, RotationY, RotationZ};
use ferriq::sim::gradient::{gradient_descent, AdamConfig, AdamOptimizer, MomentumConfig, MomentumOptimizer, VQEConfig, VQEOptimizer};
use ferriq::sim::Simulator;
use ferriq::state::observable::{PauliObservable, PauliString};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let num_qubits = 2;
    let simulator = Simulator::new(Default::default());
    let observable = PauliObservable::from_pauli_string(PauliString::from_str("ZZ")?, -1.0);

    let circuit_builder = |params: &[f64]| {
        let mut circuit = Circuit::new(num_qubits);
        circuit.add_gate(Arc::new(RotationY::new(params[0])), &[QubitId::new(0)]).unwrap();
        circuit.add_gate(Arc::new(RotationY::new(params[1])), &[QubitId::new(1)]).unwrap();
        circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)]).unwrap();
        circuit.add_gate(Arc::new(RotationZ::new(params[2])), &[QubitId::new(0)]).unwrap();
        circuit.add_gate(Arc::new(RotationZ::new(params[3])), &[QubitId::new(1)]).unwrap();
        circuit
    };

    let initial_params = vec![0.5, 0.5, 0.5, 0.5];

    let gd_result = gradient_descent(&simulator, circuit_builder, &observable, &initial_params, 0.1, 100)?;
    println!("Gradient Descent: energy {:.8} in {} iterations", gd_result.energy, gd_result.num_iterations);

    let vqe_config = VQEConfig { max_iterations: 100, learning_rate: 0.1, adaptive_learning_rate: true, ..Default::default() };
    let mut vqe_optimizer = VQEOptimizer::new(&circuit_builder, vqe_config);
    let vqe_result = vqe_optimizer.optimize(&simulator, &observable, &initial_params)?;
    println!("VQE Adaptive:     energy {:.8} in {} iterations", vqe_result.energy, vqe_result.num_iterations);

    let momentum_config = MomentumConfig { learning_rate: 0.05, momentum: 0.9, max_iterations: 100, ..Default::default() };
    let mut momentum_optimizer = MomentumOptimizer::new(&circuit_builder, momentum_config);
    let momentum_result = momentum_optimizer.optimize(&simulator, &observable, &initial_params)?;
    println!("Momentum:         energy {:.8} in {} iterations", momentum_result.energy, momentum_result.num_iterations);

    let adam_config = AdamConfig { learning_rate: 0.1, max_iterations: 100, ..Default::default() };
    let mut adam_optimizer = AdamOptimizer::new(&circuit_builder, adam_config);
    let adam_result = adam_optimizer.optimize(&simulator, &observable, &initial_params)?;
    println!("Adam:             energy {:.8} in {} iterations", adam_result.energy, adam_result.num_iterations);

    Ok(())
}
```

```text
Gradient Descent: energy -0.99999651 in 51 iterations
VQE Adaptive:     energy -0.99999996 in 72 iterations
Momentum:         energy -0.99999685 in 100 iterations
Adam:             energy -0.99999773 in 100 iterations
```

The full source also prints the initial energy, per-optimizer gradient norms
and wall-clock times, a summary table ranking all four by final energy, and
the first 10 steps of each optimizer's trajectory — see
[`ferriq-sim/examples/optimizer_comparison.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-sim/examples/optimizer_comparison.rs).
VQE's adaptive learning rate reaches the tightest energy here (-0.99999996);
momentum and Adam hit their 100-iteration cap before fully converging, which
their `status: MaxIterations` field reports directly. Wall-clock times are
omitted above since they vary run to run.

## Convergence monitoring

Tracks energy, gradient norm, and stopping criteria across a 2-qubit VQE loop
— early stopping on patience, a target-energy callback, and a verbose
diagnostic log are all backed by the same `ConvergenceMonitor`.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::{CNot, Hadamard, RotationY};
use ferriq::sim::gradient::{compute_gradient_auto, ConvergenceMonitor, MonitorConfig};
use ferriq::sim::Simulator;
use ferriq::state::observable::{Pauli, PauliObservable, PauliString};
use ferriq::state::AdaptiveState;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let num_qubits = 2;
    let simulator = Simulator::new(Default::default());

    let mut paulis = vec![Pauli::I; num_qubits];
    paulis[0] = Pauli::Z;
    paulis[1] = Pauli::Z;
    let observable = PauliObservable::from_pauli_string(PauliString::from_paulis(paulis), 1.0);

    let circuit_builder = |params: &[f64]| {
        let mut circuit = Circuit::new(num_qubits);
        let _ = circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)]);
        let _ = circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(1)]);
        let _ = circuit.add_gate(Arc::new(RotationY::new(params[0])), &[QubitId::new(0)]);
        let _ = circuit.add_gate(Arc::new(RotationY::new(params[1])), &[QubitId::new(1)]);
        let _ = circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)]);
        circuit
    };

    let config = MonitorConfig::default()
        .with_energy_tolerance(1e-4)
        .with_gradient_tolerance(1e-4)
        .with_max_iterations(50);
    let mut monitor = ConvergenceMonitor::new(config);
    let mut params = vec![0.5, 0.3];
    let learning_rate = 0.1;

    for iteration in 0..50 {
        let circuit = circuit_builder(&params);
        let result = simulator.run(&circuit)?;
        let energy = compute_expectation(&result, &observable)?;
        let grad_result = compute_gradient_auto(&simulator, circuit_builder, &observable, &params)?;

        monitor.record(iteration, energy, &grad_result.gradients, &params);
        if monitor.should_stop() {
            println!("Stopping: {}", monitor.stopping_criterion().description());
            break;
        }
        for (param, grad) in params.iter_mut().zip(grad_result.gradients.iter()) {
            *param -= learning_rate * grad;
        }
    }

    monitor.convergence_report().print();
    Ok(())
}

fn compute_expectation(
    result: &ferriq::sim::SimulationResult,
    observable: &PauliObservable,
) -> Result<f64, Box<dyn std::error::Error>> {
    let expectation = match &result.state {
        AdaptiveState::Dense(dense) => observable.expectation_value(dense)?,
        AdaptiveState::Sparse { state: sparse, .. } => {
            use ferriq::state::DenseState;
            let dense = DenseState::from_sparse(sparse)?;
            observable.expectation_value(&dense)?
        },
    };
    Ok(expectation)
}
```

```text
Stopping: Energy change below tolerance
============================================================
  CONVERGENCE REPORT
============================================================

Status: CONVERGED
Stopping criterion: Energy change below tolerance

--- Performance ---
Total iterations:    39
Avg time per step:   0.14 ms           # timing varies per run

--- Energy ---
Initial energy:      -0.29552021
Final energy:        -0.99961998
Best energy:         -0.99961998 (iter 38)
Improvement:         0.70409977

--- Gradients ---
Final gradient norm: 2.76e-2
```

The full source runs four more scenarios on the same ansatz: a progress
callback printing every 5 iterations, patience-based early stopping (which
exhausts the full 100-iteration budget here without tripping — best energy
-0.758 at iteration 99), a target-energy callback that stops the moment the
energy first drops below -0.5, and verbose mode logging every iteration's
energy delta and gradient norm — see
[`ferriq-sim/examples/convergence_monitoring.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-sim/examples/convergence_monitoring.rs).

## Gradient computation with automatic fallback

`compute_gradient_auto` tries the parameter-shift rule first and falls back to
finite differences when parameter-shift doesn't apply; `compute_gradient`
takes an explicit `GradientMethod` to force one or the other.

```toml
[dependencies]
ferriq = "0.1"
```

```rust
use ferriq::core::{Circuit, QubitId};
use ferriq::gates::standard::RotationY;
use ferriq::sim::gradient::{compute_gradient, compute_gradient_auto, GradientConfig, GradientMethod};
use ferriq::sim::Simulator;
use ferriq::state::observable::{PauliObservable, PauliString};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let simulator = Simulator::new(Default::default());

    // Observable Z0Z1 and a 2-qubit RY ansatz (one RY per parameter)
    let observable = PauliObservable::from_pauli_string(PauliString::from_str("ZZ")?, 1.0);
    let circuit_builder = |params: &[f64]| {
        let mut circuit = Circuit::new(2);
        circuit.add_gate(Arc::new(RotationY::new(params[0])), &[QubitId::new(0)]).unwrap();
        circuit.add_gate(Arc::new(RotationY::new(params[1])), &[QubitId::new(1)]).unwrap();
        circuit
    };
    let params = vec![0.5, 1.0];

    // Automatic: parameter-shift first, finite differences as fallback
    let auto = compute_gradient_auto(&simulator, circuit_builder, &observable, &params)?;
    println!("Automatic:  gradient {:?}", auto.gradients);
    println!("            method {:?}, {} evaluations", auto.method_used, auto.num_evaluations);

    // Force the parameter-shift rule
    let ps = compute_gradient(&simulator, circuit_builder, &observable, &params, &GradientConfig {
        method: GradientMethod::ParameterShift,
        ..Default::default()
    })?;
    println!("Shift rule: gradient {:?}", ps.gradients);

    // Force finite differences
    let fd = compute_gradient(&simulator, circuit_builder, &observable, &params, &GradientConfig {
        method: GradientMethod::FiniteDifference,
        epsilon: 1e-6,
        ..Default::default()
    })?;
    println!("Finite diff: gradient {:?}", fd.gradients);

    // Five steps of gradient descent using the automatic gradient
    let mut params = params;
    for i in 0..5 {
        let g = compute_gradient_auto(&simulator, circuit_builder, &observable, &params)?;
        for (p, grad) in params.iter_mut().zip(g.gradients.iter()) {
            *p -= 0.1 * grad;
        }
        println!("Iter {}: |grad| = {:.6}", i, g.norm());
    }

    Ok(())
}
```

```text
Automatic:  gradient [-0.2590347239999258, -0.7384602626041286]
            method ParameterShift, 4 evaluations
Shift rule: gradient [-0.2590347239999258, -0.7384602626041286]
Finite diff: gradient [-0.2590347238651258, -0.7384602625504222]
Iter 0: |grad| = 0.782574
Iter 1: |grad| = 0.797036
Iter 2: |grad| = 0.806947
Iter 3: |grad| = 0.812835
Iter 4: |grad| = 0.815504
```

Parameter-shift is exact (4 circuit evaluations for 2 parameters, two shifts
each) and the automatic path selects it here; finite differences agree to
about 1e-10. The snippet above adapts the real source example, which builds
its circuit from a placeholder closure that returns a gate-free
`Circuit::new(2)` and so errors out with `InvalidCircuit("Empty circuit")`
before any of its five scenarios run — the version here fills in that closure
with a real RY ansatz so the same API (`compute_gradient_auto`,
`compute_gradient`, and an explicit `GradientConfig`) actually executes. The
original source, which also shows an `Auto` config and a longer descent loop,
is at
[`ferriq-sim/examples/gradient_fallback.rs`](https://github.com/glanzz/ferriq/blob/main/ferriq-sim/examples/gradient_fallback.rs).
