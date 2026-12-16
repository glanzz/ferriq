---
myst:
  html_meta:
    description: "Noise modelling in Ferriq: depolarizing, amplitude damping, phase damping, readout error channels and hardware noise models in Rust and Python."
---

# Noise modelling

Real hardware is noisy. Ferriq's noise system (in `ferriq-core::noise`, and
in Python as `ferriq.noise`) attaches error channels to a simulation.

## Noise channels

| Channel | Models |
|---------|--------|
| `DepolarizingChannel` | Uniform Pauli errors with probability *p* |
| `AmplitudeDamping` | Energy relaxation (T₁ decay) |
| `PhaseDamping` | Pure dephasing (T₂) |
| `ReadoutError` | Bit-flip errors at measurement time |

Each channel has a Monte-Carlo counterpart (`DepolarizingMC`,
`AmplitudeDampingMC`, ...) used for trajectory-based sampling during shot
simulation.

## Hardware noise models

`HardwareNoiseModel` combines per-qubit and per-gate noise into a device
profile:

- `QubitProperties` holds T₁ and T₂ times and per-qubit error rates.
- `GateTiming` holds gate durations, so damping is applied for the right
  time.
- `TwoQubitGateProperties` and `CrosstalkProperties` model errors that
  depend on coupling.
- `GateNoise` attaches channels to specific gate types.

## Using noise from Python

`HardwareNoiseModel` takes the qubit count up front, then per-qubit and
per-gate fidelities are set through dedicated methods — there's no generic
`add_gate_error`:

```python
import ferriq

# Build a device-like noise model for a 2-qubit device
noise_model = ferriq.HardwareNoiseModel(2)
noise_model.set_single_qubit_fidelity(0, 0.99)
noise_model.set_two_qubit_gate(0, 1, fidelity=0.95, duration_us=0.3)

# Simulate with noise
config = ferriq.SimulatorConfig(noise_model=noise_model, shots=1000)
simulator = ferriq.Simulator(config)
result = simulator.run(circuit)
```

Other `HardwareNoiseModel` methods cover the rest of a device profile:
`set_readout_error(...)`, `set_qubit_t1`, `set_qubit_t2`, and
`depolarizing_single_gate`, among others.

See
[Noise simulation](../examples/python.md#noise-simulation) for a complete,
runnable comparison of ideal and noisy measurement distributions.

## Tips

- Start with a single `DepolarizingChannel` on two-qubit gates, since they
  account for most of the error on real devices.
- Use `SimulatorConfig(seed=...)` for reproducible noisy runs when
  debugging.
- Readout error is often the largest effect on shallow circuits; model it
  separately from gate noise.
