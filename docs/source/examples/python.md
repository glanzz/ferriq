---
myst:
  html_meta:
    description: "Runnable Ferriq Python examples: circuit construction, parameterized gates, noise simulation, and a VQE optimization loop, with captured output."
---

# Python examples

Each example below is a complete script. Install the package (and NumPy,
where a script imports it) and run with `python <script>.py`. Output shown
is from a real run; shot counts and anything derived from `np.random`
without a fixed seed will vary slightly run to run — those lines are marked
below.

## Getting started

Builds a 2-qubit Bell-state circuit and runs it on the local simulator.

```bash
pip install ferriq
```

```python
"""
Getting Started with Ferriq

Builds a Bell state circuit and runs it on the local simulator.
"""

import ferriq


def main():
    # Create a simple 2-qubit circuit
    builder = ferriq.CircuitBuilder(2)
    builder.h(0)
    builder.cx(0, 1)

    # Build and display
    circuit = builder.build()
    print(f"Circuit: {circuit.num_qubits} qubits, {circuit.gate_count} gates")

    # Simulate
    simulator = ferriq.Simulator()
    result = simulator.run(circuit)
    print(f"Probabilities: {result.probabilities}")


if __name__ == "__main__":
    main()
```

```text
Circuit: 2 qubits, 2 gates
Probabilities: [0.5 0.  0.  0.5]
```

## Basic circuit construction and simulation

Builds the same Bell state, then runs it two ways: a statevector simulation
for exact probabilities, and a shot-based simulation for measurement counts.

```bash
pip install ferriq
```

```python
"""
Basic Circuit Example

This example demonstrates how to create and simulate a simple quantum circuit
using Ferriq. We'll create a Bell state (maximally entangled state) and measure it.
"""

import ferriq

def main():
    # Create a circuit with 2 qubits
    print("Creating a 2-qubit circuit...")
    builder = ferriq.CircuitBuilder(2)
    
    # Apply Hadamard gate to first qubit
    builder.h(0)
    
    # Apply CNOT gate (control=0, target=1)
    builder.cx(0, 1)
    
    # Build the circuit
    circuit = builder.build()
    
    print(f"Circuit created with {circuit.num_qubits} qubits")
    print(f"Circuit depth: {circuit.depth}")
    print(f"Gate count: {circuit.gate_count}")
    
    # Configure simulator
    config = ferriq.SimulatorConfig(shots=1000)
    simulator = ferriq.Simulator(config)
    
    # Run statevector simulation
    print("\nRunning statevector simulation...")
    result = simulator.run(circuit)
    print(f"State vector: {result.state_vector}")
    print(f"Probabilities: {result.probabilities}")
    
    # Run with shots (measurements)
    print("\nRunning simulation with 1024 shots...")
    counts = simulator.run_with_shots(circuit, shots=1024)
    print(f"Measurement counts: {counts}")
    
    # Expected result: roughly 50% |00⟩ and 50% |11⟩
    print("\nExpected: Bell state with ~50% |00⟩ and ~50% |11⟩")

if __name__ == "__main__":
    main()
```

```text
Creating a 2-qubit circuit...
Circuit created with 2 qubits
Circuit depth: 2
Gate count: 2

Running statevector simulation...
State vector: [0.70710678+0.j 0.        +0.j 0.        +0.j 0.70710678+0.j]
Probabilities: [0.5 0.  0.  0.5]

Running simulation with 1024 shots...
Measurement counts: {'11': 513, '00': 511}
# shot counts vary per run; expect roughly 512/512

Expected: Bell state with ~50% |00⟩ and ~50% |11⟩
```

## Parameterized circuits

Builds a 3-qubit variational circuit (Hadamards, then RX/RY/RZ rotations
split across layers, with a CNOT entangling layer in between) and runs it
at random parameters, at a second set of random parameters, and across a
parameter sweep on the first rotation angle.

```bash
pip install ferriq numpy
```

```python
"""
Parameterized Circuit Example

This example demonstrates how to use parameterized gates in Ferriq,
which is essential for variational quantum algorithms like VQE and QAOA.
"""

import ferriq
import numpy as np

def create_variational_circuit(n_qubits, params):
    """
    Create a variational circuit with parameterized rotation gates.
    
    Args:
        n_qubits: Number of qubits
        params: List of rotation angles
        
    Returns:
        Circuit object
    """
    builder = ferriq.CircuitBuilder(n_qubits)
    
    # Layer 1: Hadamard gates
    for i in range(n_qubits):
        builder.h(i)
    
    # Layer 2: Parameterized rotations
    param_idx = 0
    for i in range(n_qubits):
        if param_idx < len(params):
            builder.rx(i, theta=params[param_idx])
            param_idx += 1
        if param_idx < len(params):
            builder.ry(i, theta=params[param_idx])
            param_idx += 1
    
    # Layer 3: Entangling layer
    for i in range(n_qubits - 1):
        builder.cx(i, i + 1)
    
    # Layer 4: More parameterized rotations
    for i in range(n_qubits):
        if param_idx < len(params):
            builder.rz(i, theta=params[param_idx])
            param_idx += 1
    
    return builder.build()

def main():
    n_qubits = 3
    n_params = 9  # 3 qubits × 3 parameters per qubit
    
    # Initialize random parameters
    print(f"Creating variational circuit with {n_qubits} qubits...")
    params = np.random.uniform(0, 2 * np.pi, n_params)
    print(f"Parameters: {params}")
    
    # Create circuit
    circuit = create_variational_circuit(n_qubits, params)
    print(f"\nCircuit depth: {circuit.depth}")
    print(f"Gate count: {circuit.gate_count}")
    
    # Simulate
    config = ferriq.SimulatorConfig(shots=1000)
    simulator = ferriq.Simulator(config)
    
    result = simulator.run(circuit)
    print(f"\nState vector amplitudes (first 4): {result.state_vector[:4]}")
    print(f"Probabilities (first 4): {result.probabilities[:4]}")
    
    # Run with different parameters
    print("\n" + "="*50)
    print("Testing with different parameters...")
    new_params = np.random.uniform(0, 2 * np.pi, n_params)
    print(f"New parameters: {new_params}")
    
    new_circuit = create_variational_circuit(n_qubits, new_params)
    new_result = simulator.run(new_circuit)
    print(f"New state vector amplitudes (first 4): {new_result.state_vector[:4]}")
    
    # Demonstrate parameter scanning
    print("\n" + "="*50)
    print("Scanning first parameter...")
    theta_values = np.linspace(0, 2*np.pi, 5)
    for theta in theta_values:
        scan_params = params.copy()
        scan_params[0] = theta
        scan_circuit = create_variational_circuit(n_qubits, scan_params)
        scan_result = simulator.run(scan_circuit)
        prob_sum = np.sum(scan_result.probabilities[:4])
        print(f"  θ={theta:.2f}: P(first 4 states) = {prob_sum:.4f}")

if __name__ == "__main__":
    main()
```

```text
Creating variational circuit with 3 qubits...
Parameters: [4.86141962 0.33178503 6.26452299 0.79662614 2.98127761 3.68363688
 3.73985881 1.93362191 5.44073367]
# random parameters vary per run

Circuit depth: 6
Gate count: 14

State vector amplitudes (first 4): [-0.19063353+0.00845951j  0.55822238+0.34526669j -0.08283056+0.25122848j
  0.12000311-0.09199639j]
Probabilities (first 4): [0.03641271 0.43082131 0.06997665 0.02286408]

==================================================
Testing with different parameters...
New parameters: [2.26188708 3.00092412 6.02339976 2.34220197 5.17475041 6.13559686
 6.07482761 2.8942818  5.21691447]
New state vector amplitudes (first 4): [-0.05772206+0.17766407j -0.05593745+0.52684216j -0.02649165+0.3958398j
  0.02616722+0.18364915j]

==================================================
Scanning first parameter...
  θ=0.00: P(first 4 states) = 0.5601
  θ=1.57: P(first 4 states) = 0.5601
  θ=3.14: P(first 4 states) = 0.5601
  θ=4.71: P(first 4 states) = 0.5601
  θ=6.28: P(first 4 states) = 0.5601
```

The scan holds `params[1:]` fixed and only varies `θ₀`, the angle on the
first RX gate. The sum over the first four basis states stays constant
across the sweep because the circuit measures in the computational basis
and that marginal happens not to depend on `θ₀` for this particular
parameter set — a reminder to check which parameters actually move the
observable you care about before scanning them.

## Noise simulation

Compares an ideal simulation against two noisy device profiles: uniform
single-qubit fidelity loss, and a two-qubit coupling error on the CNOT
chain. The shipped `ferriq-py/examples/noise_simulation.py` targets an
older `HardwareNoiseModel` constructor and an `add_gate_error` method that
the installed package no longer exposes; the version below is adapted to
the current API — `HardwareNoiseModel(num_qubits)` plus
`set_single_qubit_fidelity` and `set_two_qubit_gate` — while keeping the
same structure and comparison.

```bash
pip install ferriq numpy
```

```python
"""
Noise Simulation Example

This example demonstrates how to simulate quantum circuits with realistic
noise models in Ferriq. We'll compare ideal and noisy simulations.
"""

import ferriq
import numpy as np

def create_test_circuit(n_qubits):
    """Create a test circuit with multiple gate layers."""
    builder = ferriq.CircuitBuilder(n_qubits)

    # Layer 1: Hadamard
    for i in range(n_qubits):
        builder.h(i)

    # Layer 2: CNOT chain
    for i in range(n_qubits - 1):
        builder.cx(i, i + 1)

    # Layer 3: More rotations
    for i in range(n_qubits):
        builder.rz(i, theta=np.pi/4)

    return builder.build()

def main():
    n_qubits = 3
    n_shots = 2000

    # Create circuit
    print(f"Creating {n_qubits}-qubit test circuit...")
    circuit = create_test_circuit(n_qubits)
    print(f"Circuit depth: {circuit.depth}, gates: {circuit.gate_count}")

    # Ideal simulation
    print("\n" + "="*50)
    print("IDEAL SIMULATION (no noise)")
    print("="*50)

    ideal_config = ferriq.SimulatorConfig(shots=n_shots)
    ideal_sim = ferriq.Simulator(ideal_config)

    ideal_result = ideal_sim.run(circuit)
    ideal_counts = ideal_sim.run_with_shots(circuit, shots=n_shots)

    print(f"State vector (first 4): {ideal_result.state_vector[:4]}")
    print(f"Measurement counts: {ideal_counts}")

    # Noisy simulation - low single-qubit fidelity
    print("\n" + "="*50)
    print("NOISY SIMULATION (low single-qubit fidelity)")
    print("="*50)

    noise_model = ferriq.HardwareNoiseModel(n_qubits)
    for q in range(n_qubits):
        noise_model.set_single_qubit_fidelity(q, 0.95)  # 5% single-qubit error

    print("Noise model: 95% single-qubit gate fidelity on every qubit")

    noisy_config = ferriq.SimulatorConfig(noise_model=noise_model, shots=n_shots)
    noisy_sim = ferriq.Simulator(noisy_config)

    noisy_counts = noisy_sim.run_with_shots(circuit, shots=n_shots)
    print(f"Measurement counts: {noisy_counts}")

    # Noisy simulation - a two-qubit coupling error
    print("\n" + "="*50)
    print("NOISY SIMULATION (two-qubit coupling error)")
    print("="*50)

    noise_model2 = ferriq.HardwareNoiseModel(n_qubits)
    for q in range(n_qubits - 1):
        noise_model2.set_two_qubit_gate(q, q + 1, fidelity=0.9, duration_us=0.3)

    print("Noise model: 90% two-qubit gate fidelity on each coupled pair")

    noisy_config2 = ferriq.SimulatorConfig(noise_model=noise_model2, shots=n_shots)
    noisy_sim2 = ferriq.Simulator(noisy_config2)

    noisy_counts2 = noisy_sim2.run_with_shots(circuit, shots=n_shots)
    print(f"Measurement counts: {noisy_counts2}")

    # Compare distributions
    print("\n" + "="*50)
    print("COMPARISON")
    print("="*50)

    all_states = set(ideal_counts.keys()) | set(noisy_counts.keys()) | set(noisy_counts2.keys())
    print(f"{'State':<10} {'Ideal':<10} {'LowFid':<10} {'Coupling':<10}")
    print("-" * 40)

    for state in sorted(all_states)[:8]:  # Show first 8 states
        ideal_prob = ideal_counts.get(state, 0) / n_shots
        noisy_prob = noisy_counts.get(state, 0) / n_shots
        noisy_prob2 = noisy_counts2.get(state, 0) / n_shots
        print(f"{state:<10} {ideal_prob:<10.4f} {noisy_prob:<10.4f} {noisy_prob2:<10.4f}")

if __name__ == "__main__":
    main()
```

```text
Creating 3-qubit test circuit...
Circuit depth: 4, gates: 8

==================================================
IDEAL SIMULATION (no noise)
==================================================
State vector (first 4): [0.13529903-0.32664074j 0.32664074-0.13529903j 0.32664074-0.13529903j
 0.32664074+0.13529903j]
Measurement counts: {'010': 239, '101': 253, '110': 232, '100': 241, '111': 252, '001': 279, '000': 269, '011': 235}
# shot counts vary per run

==================================================
NOISY SIMULATION (low single-qubit fidelity)
==================================================
Noise model: 95% single-qubit gate fidelity on every qubit
Measurement counts: {'101': 231, '001': 262, '110': 250, '111': 247, '000': 267, '100': 236, '011': 246, '010': 261}
# shot counts vary per run

==================================================
NOISY SIMULATION (two-qubit coupling error)
==================================================
Noise model: 90% two-qubit gate fidelity on each coupled pair
Measurement counts: {'100': 267, '110': 259, '000': 265, '111': 234, '010': 233, '001': 250, '101': 251, '011': 241}
# shot counts vary per run

==================================================
COMPARISON
==================================================
State      Ideal      LowFid     Coupling  
----------------------------------------
000        0.1345     0.1335     0.1325    
001        0.1395     0.1310     0.1250    
010        0.1195     0.1305     0.1165    
011        0.1175     0.1230     0.1205    
100        0.1205     0.1180     0.1335    
101        0.1265     0.1155     0.1255    
110        0.1160     0.1250     0.1295    
111        0.1260     0.1235     0.1170
```

The Hadamard-then-CNOT-chain circuit spreads probability close to evenly
across all eight basis states already, and the trailing RZ layer only
shifts phase, not measurement probability. So the ideal, low-fidelity, and
coupling-error distributions land close together here (each around
0.125 ± 0.015) — the shot noise from 2000 samples is comparable in size to
the fidelity loss itself at these error rates. Larger circuits or higher
error rates make the gap between ideal and noisy distributions easier to
see.

## VQE optimization loop

A from-scratch VQE example: a hardware-efficient ansatz, a Z-expectation
estimator built from measurement probabilities, finite-difference
gradients, and a gradient-descent loop with learning-rate decay, optimizing
a 2-qubit Hamiltonian with a known ground-state energy.

```bash
pip install ferriq numpy
```

```python
"""
VQE (Variational Quantum Eigensolver) Example

This example demonstrates a simple VQE implementation using Ferriq.
We'll find the ground state energy of a simple Hamiltonian using
a variational quantum circuit.

Note: This is a simplified educational example. Production VQE
implementations would use more sophisticated optimizers and ansatzes.
"""

import ferriq
import numpy as np

def create_ansatz(n_qubits, params):
    """
    Create a hardware-efficient ansatz circuit.
    
    Args:
        n_qubits: Number of qubits
        params: Variational parameters (list of angles)
        
    Returns:
        Circuit object
    """
    builder = ferriq.CircuitBuilder(n_qubits)
    
    param_idx = 0
    depth = 2  # Number of layers
    
    for layer in range(depth):
        # Rotation layer
        for i in range(n_qubits):
            if param_idx < len(params):
                builder.ry(i, theta=params[param_idx])
                param_idx += 1
        
        # Entanglement layer
        for i in range(n_qubits - 1):
            builder.cx(i, i + 1)
        
        # More rotations
        for i in range(n_qubits):
            if param_idx < len(params):
                builder.rz(i, theta=params[param_idx])
                param_idx += 1
    
    return builder.build()

def measure_z_expectation(simulator, circuit, qubit_idx):
    """
    Measure expectation value of Z operator on a specific qubit.
    
    For a qubit, <Z> = P(|0⟩) - P(|1⟩)
    
    Args:
        simulator: Simulator instance
        circuit: Circuit to measure
        qubit_idx: Which qubit to measure
        
    Returns:
        Expectation value of Z
    """
    result = simulator.run(circuit)
    probs = result.probabilities
    
    # Calculate <Z> from probabilities
    expectation = 0.0
    n_states = len(probs)
    
    for state_idx in range(n_states):
        # Check if qubit_idx is |0⟩ or |1⟩ in this computational basis state
        if (state_idx >> qubit_idx) & 1:  # Qubit is in |1⟩
            expectation -= probs[state_idx]
        else:  # Qubit is in |0⟩
            expectation += probs[state_idx]
    
    return expectation

def compute_energy(simulator, circuit, hamiltonian):
    """
    Compute energy for a simple Hamiltonian.
    
    Hamiltonian is represented as [(coeff, qubit, pauli), ...]
    where pauli is 'Z', 'X', or 'I'
    
    For simplicity, we only implement Z measurements here.
    """
    energy = 0.0
    
    for coeff, qubit, pauli in hamiltonian:
        if pauli == 'Z':
            exp_val = measure_z_expectation(simulator, circuit, qubit)
            energy += coeff * exp_val
        elif pauli == 'I':
            energy += coeff
    
    return energy

def vqe_optimization(n_qubits, hamiltonian, n_iterations=20):
    """
    Run VQE optimization.
    
    Args:
        n_qubits: Number of qubits
        hamiltonian: List of (coefficient, qubit, pauli) tuples
        n_iterations: Number of optimization iterations
        
    Returns:
        Optimal parameters and final energy
    """
    # Initialize parameters
    n_params = n_qubits * 4  # 2 params per qubit per layer, 2 layers
    params = np.random.uniform(0, 2*np.pi, n_params)
    
    # Configure simulator
    config = ferriq.SimulatorConfig(shots=1000)
    simulator = ferriq.Simulator(config)
    
    # Simple gradient descent
    learning_rate = 0.1
    epsilon = 0.01  # For numerical gradients
    
    print("Starting VQE optimization...")
    print(f"Initial parameters: {params}")
    
    for iteration in range(n_iterations):
        # Create circuit with current parameters
        circuit = create_ansatz(n_qubits, params)
        
        # Compute current energy
        energy = compute_energy(simulator, circuit, hamiltonian)
        
        if iteration % 5 == 0:
            print(f"Iteration {iteration}: Energy = {energy:.6f}")
        
        # Compute gradients (finite difference)
        gradients = np.zeros_like(params)
        for i in range(len(params)):
            # Forward difference
            params_plus = params.copy()
            params_plus[i] += epsilon
            circuit_plus = create_ansatz(n_qubits, params_plus)
            energy_plus = compute_energy(simulator, circuit_plus, hamiltonian)
            
            # Backward difference
            params_minus = params.copy()
            params_minus[i] -= epsilon
            circuit_minus = create_ansatz(n_qubits, params_minus)
            energy_minus = compute_energy(simulator, circuit_minus, hamiltonian)
            
            # Central difference
            gradients[i] = (energy_plus - energy_minus) / (2 * epsilon)
        
        # Update parameters
        params -= learning_rate * gradients
        
        # Decay learning rate
        learning_rate *= 0.95
    
    # Final energy
    final_circuit = create_ansatz(n_qubits, params)
    final_energy = compute_energy(simulator, final_circuit, hamiltonian)
    
    return params, final_energy

def main():
    n_qubits = 2
    
    # Define a simple Hamiltonian: H = -0.5*Z0 - 0.3*Z1 + 0.2*I
    # This has ground state energy around -0.8
    hamiltonian = [
        (-0.5, 0, 'Z'),  # -0.5 * Z on qubit 0
        (-0.3, 1, 'Z'),  # -0.3 * Z on qubit 1
        (0.2, 0, 'I'),   # Constant offset
    ]
    
    print("="*60)
    print("VQE Example: Finding Ground State Energy")
    print("="*60)
    print(f"Hamiltonian: H = -0.5*Z₀ - 0.3*Z₁ + 0.2*I")
    print(f"Number of qubits: {n_qubits}")
    print(f"Theoretical minimum: -0.5 - 0.3 + 0.2 = -0.6")
    print()
    
    # Run VQE
    optimal_params, final_energy = vqe_optimization(n_qubits, hamiltonian, n_iterations=30)
    
    print("\n" + "="*60)
    print("RESULTS")
    print("="*60)
    print(f"Final energy: {final_energy:.6f}")
    print(f"Optimal parameters: {optimal_params}")
    print(f"Theoretical ground state: -0.6")
    print(f"Error: {abs(final_energy - (-0.6)):.6f}")

if __name__ == "__main__":
    main()
```

```text
============================================================
VQE Example: Finding Ground State Energy
============================================================
Hamiltonian: H = -0.5*Z₀ - 0.3*Z₁ + 0.2*I
Number of qubits: 2
Theoretical minimum: -0.5 - 0.3 + 0.2 = -0.6

Starting VQE optimization...
Initial parameters: [0.82780114 2.79804169 1.52562542 2.14762621 3.27885834 1.18345666
 3.69556322 2.43164838]
# random initial parameters vary per run
Iteration 0: Energy = 0.484182
Iteration 5: Energy = 0.357161
Iteration 10: Energy = 0.243427
Iteration 15: Energy = 0.149591
Iteration 20: Energy = 0.076155
Iteration 25: Energy = 0.020233

============================================================
RESULTS
============================================================
Final energy: -0.021887
Optimal parameters: [1.5697416  2.94013302 1.51501016 2.11479641 3.03575003 0.79471248
 3.69556322 2.43164838]
Theoretical ground state: -0.6
Error: 0.578113
```

This run stalls well short of the theoretical minimum, 0.58 away from -0.6
after 30 iterations. That isn't a bug in the script so much as a weak
ansatz-optimizer pairing for this Hamiltonian: the hardware-efficient
ansatz above couples all four parameters per qubit through shared RY/RZ
layers, finite-difference gradients at a fixed 0.1 learning rate with decay
take small, noisy steps, and 1000-shot sampling adds estimation noise on
top of that. Expect a different random seed to land somewhere else in the
same ballpark rather than reliably near -0.6; the compiled-Rust VQE example
on the [variational algorithms page](variational.md) uses a gradient-aware
optimizer and converges far closer to its target energy in a comparable
number of iterations.
