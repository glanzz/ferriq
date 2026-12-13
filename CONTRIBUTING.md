# Contributing to Ferriq

Thanks for helping make Ferriq better. Bug reports, examples, docs, new gates,
compiler passes and performance work are all welcome.

## Quick start

```bash
git clone https://github.com/glanzz/simq.git
cd simq
cargo build --workspace --exclude ferriq-py
cargo test  --workspace --exclude ferriq-py
```

`ferriq-py` is a PyO3 extension module, so it is built with
[maturin](https://www.maturin.rs/) rather than plain `cargo`:

```bash
cd ferriq-py
pip install maturin
maturin develop --release
pytest
```

## Before you open a pull request

- `cargo fmt --all` and `cargo clippy --all-targets --all-features -- -D warnings` pass.
- `cargo test --workspace --exclude ferriq-py` passes, with and without `--all-features`.
- New behaviour has a test. Numerical changes are checked against a reference
  (an exact matrix, or Qiskit / qulacs output) to 1e-10 or better.
- Performance claims come with the command that reproduces them
  (see the [ferriq-benchmarks](https://github.com/glanzz/ferriq-benchmarks) repository).
- User-facing changes are reflected in the docs under `docs/source/`.

## Finding something to work on

- Issues labelled
  [good first issue](https://github.com/glanzz/simq/labels/good%20first%20issue)
  are small and well scoped.
- Issues labelled
  [help wanted](https://github.com/glanzz/simq/labels/help%20wanted)
  are bigger and need someone to own them.
- If you plan a large change, open an issue first so we can agree on the
  approach before you write the code.

## Reporting bugs

Use the bug report template and include a minimal circuit that reproduces the
problem, what you expected, and what you got. For security problems, follow
[SECURITY.md](SECURITY.md) instead of opening a public issue.

## Conduct

Everyone taking part in this project is expected to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## License

By contributing, you agree that your contributions are dual licensed under
the MIT and Apache-2.0 licenses, as described in the README, without any
additional terms or conditions.

The full contributor guide, including the architecture overview and coding
standards, lives at <https://glanzz.github.io/simq/contributing/>.
