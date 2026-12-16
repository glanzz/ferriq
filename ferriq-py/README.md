# ferriq

Python bindings for [Ferriq](https://github.com/glanzz/ferriq), an exact
state-vector quantum simulator written in Rust.

## Installation

```bash
pip install ferriq
```

Wheels cover Python 3.9 and later on Linux (x86_64 and aarch64), macOS
(Intel and Apple silicon) and Windows (x64). Other platforms build from the
source distribution, which needs Rust 1.85 or newer.

To run Qiskit circuits on Ferriq, install the Qiskit extra:

```bash
pip install "ferriq[qiskit]"
```

To build from a clone of the repository instead:

```bash
cd ferriq-py
pip install maturin
maturin develop --release
```

## Quick start

```python
import ferriq

builder = ferriq.CircuitBuilder(2)
builder.h(0)
builder.cx(0, 1)
circuit = builder.build()

simulator = ferriq.Simulator()
result = simulator.run(circuit)
print(result.probabilities)
```

## Features

- Circuit construction with standard, parameterized, and custom gates
- Local simulation with dense and sparse state vectors, plus experimental IBM Quantum backend support
- Noise channels and hardware noise models
- Circuit compilation and optimization passes
- Circuit visualization: ASCII diagrams, Bloch sphere plots and histograms
- Qiskit V2 Sampler and Estimator backed by Ferriq (`ferriq.qiskit`); see the [Qiskit guide](https://glanzz.github.io/ferriq/guide/qiskit.html)

## Development

```bash
pip install -e ".[dev]"
maturin develop
pytest
```

## License

MIT OR Apache-2.0
