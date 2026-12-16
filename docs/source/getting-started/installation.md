---
myst:
  html_meta:
    description: "Install Ferriq, a quantum simulator in Rust: add the Rust crate to Cargo.toml or build the Python bindings with maturin."
---

# Installation

Ferriq is a Rust workspace with an optional Python extension. Follow the
section for the language you use.

## Rust

Add the umbrella crate to your `Cargo.toml`:

```toml
[dependencies]
ferriq = "0.1"
```

To follow `main` instead, depend on the Git repository:

```toml
[dependencies]
ferriq = { git = "https://github.com/glanzz/ferriq" }
```

```{note}
Ferriq was called SimQ before. The Python bindings are not on PyPI yet, so
build them from source as shown below.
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
cd ferriq
cargo build --workspace --exclude ferriq-py
cargo test  --workspace --exclude ferriq-py
```

```{note}
`ferriq-py` is a PyO3 extension module. It links only when a Python
interpreter loads it, so plain `cargo build` and `cargo test` runs leave it
out. Build it with maturin instead, as shown below.
```

## Python

The Python bindings live in the [`ferriq-py`](https://github.com/glanzz/ferriq/tree/main/ferriq-py)
crate and are built with [maturin](https://www.maturin.rs/):

```bash
git clone https://github.com/glanzz/ferriq.git
cd ferriq/ferriq-py

# Create and activate a virtual environment (recommended)
python -m venv .venv
source .venv/bin/activate

# Build and install the extension in development mode
pip install maturin
maturin develop --release
```

Verify the install:

```python
import ferriq
print(ferriq.__version__)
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
