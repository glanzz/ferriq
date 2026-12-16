---
myst:
  html_meta:
    description: "Install Ferriq, a quantum simulator in Rust: add the Rust crate to Cargo.toml or install the Python package from PyPI."
---

# Installation

Ferriq is a Rust workspace with an optional Python extension. Follow the
section for the language you use.

## Rust

Add the umbrella crate to your `Cargo.toml`:

```toml
[dependencies]
ferriq = "0.2"
```

To follow `main` instead, depend on the Git repository:

```toml
[dependencies]
ferriq = { git = "https://github.com/glanzz/ferriq" }
```

```{note}
Ferriq was called SimQ before.
```

The `ferriq` crate re-exports the subcrates (`ferriq-core`, `ferriq-gates`,
`ferriq-sim`, `ferriq-state`, `ferriq-compiler`), so one dependency is
enough. The experimental hardware backends in `ferriq-backend` are
re-exported only with the `experimental-backend` feature.

### Requirements

- Rust 1.75 or newer (`rustup update` gets the latest stable)
- No system dependencies, since everything builds with `cargo`

### Building from source

```bash
git clone https://github.com/glanzz/ferriq.git
cd simq
cargo build --workspace --exclude ferriq-py
cargo test  --workspace --exclude ferriq-py
```

```{note}
`ferriq-py` is a PyO3 extension module. It links only when a Python
interpreter loads it, so plain `cargo build` and `cargo test` runs leave it
out. Build it with maturin instead, as shown below.
```

## Python

Install the package from PyPI. It needs Python 3.9 or later.

```bash
pip install ferriq
```

PyPI has prebuilt wheels for Linux (x86_64 and aarch64) and Windows (x64).
The macOS wheels are not published yet, so on a Mac pip builds Ferriq from
the source package. That needs a Rust toolchain, which you can install with
[rustup](https://rustup.rs/).

To use Ferriq as a Qiskit backend, install the `qiskit` extra, which brings
in Qiskit 1.2 or a 2.x release:

```bash
pip install "ferriq[qiskit]"
```

Verify the install:

```python
import ferriq
print(ferriq.__version__)
```

### Building from source

The Python bindings live in the [`ferriq-py`](https://github.com/glanzz/ferriq/tree/main/ferriq-py)
crate. To build them from a clone of the repository, use
[maturin](https://www.maturin.rs/):

```bash
git clone https://github.com/glanzz/ferriq.git
cd simq/ferriq-py

# Create and activate a virtual environment (recommended)
python -m venv .venv
source .venv/bin/activate

# Build and install the extension in development mode
pip install maturin
maturin develop --release
```

### Development install

To work on the bindings themselves (tests, benchmarks, docs tooling):

```bash
cd ferriq-py
pip install -e ".[dev]"
maturin develop
pytest
```

## Next steps

- [Quickstart (Rust)](quickstart-rust.md): your first circuit in Rust
- [Quickstart (Python)](quickstart-python.md): your first circuit in Python
