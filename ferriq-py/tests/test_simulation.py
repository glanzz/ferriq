import pytest
import ferriq
import numpy as np

def test_simulator_config():
    config = ferriq.SimulatorConfig(shots=2048)
    assert config.shots == 2048
    
    # Test default values
    default_config = ferriq.SimulatorConfig()
    assert default_config.shots == 1024

def test_simulator_creation():
    sim = ferriq.Simulator()
    assert sim is not None
    
    config = ferriq.SimulatorConfig(shots=100)
    sim_with_config = ferriq.Simulator(config)
    assert sim_with_config is not None

def test_run_bell_state():
    # Create Bell state (|00> + |11>) / sqrt(2)
    builder = ferriq.CircuitBuilder(2)
    builder.h(0)
    builder.cx(0, 1)
    circuit = builder.build()
    
    sim = ferriq.Simulator()
    result = sim.run(circuit)
    
    # Check state vector
    state_vector = result.state_vector
    assert len(state_vector) == 4
    
    # Check probabilities
    probs = result.probabilities
    assert len(probs) == 4
    # Bell state should have |00> and |11> with 50% probability each
    assert abs(probs[0] - 0.5) < 0.01 or abs(probs[3] - 0.5) < 0.01

def test_single_qubit_gate():
    builder = ferriq.CircuitBuilder(1)
    builder.x(0)  # |1>
    circuit = builder.build()
    
    sim = ferriq.Simulator()
    result = sim.run(circuit)
    
    # Check probabilities - should be 100% in |1> state
    probs = result.probabilities
    assert abs(probs[1] - 1.0) < 0.01
    assert abs(probs[0]) < 0.01

def test_hadamard_gate():
    builder = ferriq.CircuitBuilder(1)
    builder.h(0)
    circuit = builder.build()
    
    sim = ferriq.Simulator()
    result = sim.run(circuit)
    
    # Check probabilities - should be 50/50
    probs = result.probabilities
    assert abs(probs[0] - 0.5) < 0.01
    assert abs(probs[1] - 0.5) < 0.01


def _bell():
    builder = ferriq.CircuitBuilder(2)
    builder.h(0)
    builder.cx(0, 1)
    return builder.build()


def test_seed_repeats_noiseless_shots():
    circuit = _bell()
    a = ferriq.Simulator(ferriq.SimulatorConfig(seed=4)).run_with_shots(circuit, 200)
    b = ferriq.Simulator(ferriq.SimulatorConfig(seed=4)).run_with_shots(circuit, 200)
    assert a == b
    assert set(a) <= {"00", "11"}
    assert sum(a.values()) == 200


def test_seed_repeats_noisy_shots():
    noise = ferriq.HardwareNoiseModel(2)
    noise.set_two_qubit_gate(0, 1, fidelity=0.9, duration_us=0.3)
    config = ferriq.SimulatorConfig(seed=9, noise_model=noise)
    a = ferriq.Simulator(config).run_with_shots(_bell(), 300)
    b = ferriq.Simulator(config).run_with_shots(_bell(), 300)
    assert a == b
    # With 90% fidelity some shots land on 01 or 10
    assert a.get("01", 0) + a.get("10", 0) > 0


def test_different_seeds_differ():
    builder = ferriq.CircuitBuilder(6)
    for q in range(6):
        builder.h(q)
    circuit = builder.build()
    a = ferriq.Simulator(ferriq.SimulatorConfig(seed=1)).run_with_shots(circuit, 500)
    b = ferriq.Simulator(ferriq.SimulatorConfig(seed=2)).run_with_shots(circuit, 500)
    assert a != b


def test_shot_keys_put_qubit_zero_on_the_right():
    builder = ferriq.CircuitBuilder(3)
    builder.x(0)
    counts = ferriq.Simulator().run_with_shots(builder.build(), 10)
    assert counts == {"001": 10}


def test_noiseless_shots_follow_probabilities():
    builder = ferriq.CircuitBuilder(1)
    builder.ry(0, theta=2 * np.arcsin(np.sqrt(0.2)))  # P(1) = 0.2
    counts = ferriq.Simulator(ferriq.SimulatorConfig(seed=0)).run_with_shots(
        builder.build(), 20000
    )
    assert abs(counts.get("1", 0) / 20000 - 0.2) < 0.015


def test_sparse_final_state_shots_hit_only_stored_outcomes():
    # A 20-qubit GHZ state keeps two amplitudes, so the simulator ends with
    # a sparse state and samples it without building a dense copy.
    builder = ferriq.CircuitBuilder(20)
    builder.h(0)
    for q in range(19):
        builder.cx(q, q + 1)
    counts = ferriq.Simulator(ferriq.SimulatorConfig(seed=3)).run_with_shots(
        builder.build(), 4000
    )
    assert set(counts) == {"0" * 20, "1" * 20}
    assert sum(counts.values()) == 4000
    assert abs(counts["0" * 20] / 4000 - 0.5) < 0.04


def test_shots_follow_probabilities_of_uneven_state():
    builder = ferriq.CircuitBuilder(12)
    for q in range(3):
        builder.ry(q, 0.4 + q)
    builder.cx(0, 11)
    circuit = builder.build()
    probs = ferriq.Simulator().run(circuit).probabilities
    shots = 40000
    counts = ferriq.Simulator(ferriq.SimulatorConfig(seed=5)).run_with_shots(circuit, shots)
    assert sum(counts.values()) == shots
    for key, count in counts.items():
        assert probs[int(key, 2)] > 0
    for index in np.nonzero(probs > 0.01)[0]:
        key = format(int(index), "012b")
        assert abs(counts.get(key, 0) / shots - probs[index]) < 0.01
