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

```python
import ferriq

builder = ferriq.CircuitBuilder(2)
builder.h(0)
builder.cx(0, 1)
circuit = builder.build()

# A noise model for a 2-qubit device. It starts with default error rates,
# which you can change per qubit and per qubit pair.
noise_model = ferriq.HardwareNoiseModel(2)
noise_model.set_two_qubit_gate(0, 1, fidelity=0.99, duration_us=0.3)
noise_model.set_single_qubit_fidelity(0, 0.999)
noise_model.set_readout_error(0, p01=0.02, p10=0.03)

# Simulate with noise
config = ferriq.SimulatorConfig(noise_model=noise_model, shots=1000, seed=7)
simulator = ferriq.Simulator(config)
counts = simulator.run_with_shots(circuit, shots=1000)

# Or start from a device preset
falcon = ferriq.HardwareNoiseModel.ibm_falcon_5q()
```

[`ferriq-py/examples/noise_simulation.py`](https://github.com/glanzz/ferriq/blob/main/ferriq-py/examples/noise_simulation.py)
is a commented walkthrough. It builds noise channels, attaches them to a
hardware model, and compares noisy and ideal measurement distributions.

## Tips

- Start with a single `DepolarizingChannel` on two-qubit gates, since they
  account for most of the error on real devices.
- Use `SimulatorConfig(seed=...)` for reproducible noisy runs when
  debugging.
- Readout error is often the largest effect on shallow circuits; model it
  separately from gate noise.
