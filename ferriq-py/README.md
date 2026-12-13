# ferriq

Python bindings for [Ferriq](https://github.com/glanzz/simq), an exact
state-vector quantum simulator written in Rust.

## Installation

The bindings are not on PyPI yet. Build them from a clone of the repository:

```bash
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
- Circuit visualization (ASCII, LaTeX, Bloch sphere, histograms)

## Development

```bash
pip install -e ".[dev]"
maturin develop
pytest
```

## License

MIT OR Apache-2.0
