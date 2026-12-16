---
myst:
  html_meta:
    description: "Contribute to Ferriq: development environment setup, workspace layout, coding standards, commit conventions, and the pull-request workflow."
---

# Contributing to Ferriq

Bug reports, docs, examples, optimization passes and new gates are all
welcome. This page covers the steps from cloning the repository to a merged
pull request.

## Development setup

### Prerequisites

- Rust 1.75 or newer. Install it with [rustup](https://rustup.rs/), then run
  `rustup component add rustfmt clippy`.
- Python 3.9 or newer, [maturin](https://www.maturin.rs/) and Rust 1.85 or
  newer, only if you work on the Python bindings.
- There are no other system dependencies.

### Clone and build

```bash
git clone https://github.com/glanzz/ferriq.git
cd ferriq

# Build everything except the Python extension
cargo build --workspace --exclude ferriq-py

# Run the test suite
cargo test --workspace --exclude ferriq-py
```

```{note}
`ferriq-py` is a PyO3 extension module, and a plain `cargo build` cannot
link it. Build it with maturin instead, as shown below.
```

### Python bindings setup

```bash
cd ferriq-py
pip install -e ".[dev]"
maturin develop
pytest
```

## Making changes

1. Fork the repository and create a branch off `main` with a descriptive
   name (`gate_fusion_fix`, `docs-vqe-guide`, ...).
2. Find the crate the change belongs in. The
   [architecture overview](../architecture/index.md) lists what each crate
   does. Types shared by several crates belong in `ferriq-core`.
3. Write tests first, or at least alongside the code. See
   [Testing](testing.md). Every crate has unit tests plus `tests/`
   integration suites, and optimization passes need semantic-equivalence
   tests.
4. Document as you go. Public items need rustdoc comments, ideally with
   runnable examples, which `cargo test` compiles. A user-facing feature
   should also update this documentation site
   ([how](documentation.md)).

## Before you push

CI runs these checks, so run them locally first:

```bash
cargo fmt -- --check                                             # formatting
cargo clippy --all-targets --all-features -- -D warnings         # lints
cargo build --verbose --all-features --workspace --exclude ferriq-py
cargo test  --workspace --exclude ferriq-py
```

The checked-in `rustfmt.toml` sets the formatting and `clippy.toml` sets the
lints. Please don't work around them by hand.

For Python changes:

```bash
cd ferriq-py && maturin develop && pytest
```

## Pull requests

- Keep each PR to one logical change.
- Say in the description what changed, why, and how you tested it.
- For a performance-sensitive change, include before and after numbers
  from the Criterion benchmarks (`cargo bench`).
- CI (fmt, clippy, build, tests) must pass before review.

## Performance-sensitive code

People pick Ferriq for speed, so:

- Avoid allocation in hot loops (`smallvec` is available workspace-wide).
- Keep the SIMD paths. Check the `ferriq-state` and `ferriq-gates` kernels
  before you change state application code.
- Keep the compile-time caching guarantees
  ([details](../guide/gates-caching.md)). Cached matrices must stay
  exact-match only.
- Run the relevant Criterion benchmarks and include results in the PR.

## License

By contributing you agree that your work is dual-licensed under
[MIT](https://github.com/glanzz/ferriq/blob/main/LICENSE-MIT) and
[Apache-2.0](https://github.com/glanzz/ferriq/blob/main/LICENSE-APACHE),
like the rest of the project.
