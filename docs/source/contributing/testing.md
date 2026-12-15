---
myst:
  html_meta:
    description: "Testing Ferriq: unit, integration, doc, and property-based tests, end-to-end suites, Python pytest, and Criterion benchmarks."
---

# Testing

Ferriq has several layers of tests, from doc tests to property-based
semantic-equivalence checks. This page lists what exists and what new code
should add.

## Running the suites

```bash
# Everything (except the Python extension)
cargo test --workspace --exclude ferriq-py

# A single crate
cargo test -p ferriq-state

# A single integration test file
cargo test -p ferriq-sim --test vqe_qaoa_e2e

# Python bindings
cd ferriq-py && maturin develop && pytest
```

## Test layers

### Unit tests

These sit next to the code in `#[cfg(test)] mod tests` blocks and check a
single function or type quickly.

### Doc tests

Every rustdoc example compiles and runs under `cargo test`. Prefer doc
tests for public API examples, since they document and check the API in
one place.

### Integration / end-to-end tests

Each crate has a `tests/` directory. The main suites:

| Suite | Verifies |
|-------|----------|
| `ferriq/tests/comprehensive_e2e.rs` | The fluent API end to end |
| `ferriq-sim/tests/kernel_correctness.rs` | Gate kernels against reference math |
| `ferriq-sim/tests/vqe_qaoa_e2e.rs`, `qaoa_internals.rs` | Variational workflows converge |
| `ferriq-sim/tests/execution_engine_internals.rs` | Adaptive executor behaviour |
| `ferriq-state/tests/*_e2e.rs` | Sparse/dense/COW states, measurement, observables, SIMD |
| `ferriq-compiler` suites | Pass semantic equivalence |

### Property-based tests

`proptest` is a workspace dependency. Use it for anything with an algebraic
invariant, e.g. "optimized circuits produce the same state vector as the
original for random circuits" or "measurement counts sum to shots".

### Numerical assertions

Use `approx` (`assert_relative_eq!`, `assert_abs_diff_eq!`) rather than
exact float comparison. Simulator seeds (`SimulatorConfig::with_seed`) make
sampling deterministic in tests.

## What new code needs

- A bug fix needs a regression test that fails without the fix.
- A new gate needs tests for matrix correctness, unitarity, and application
  to a known state.
- An optimization pass needs semantic-equivalence property tests plus
  before and after gate-count assertions.
- A simulator or engine change should run `kernel_correctness` and the e2e
  suites, and add cases for new configuration paths.
- A Python API change needs pytest coverage in `ferriq-py/tests/`.

## Benchmarks

Criterion benchmarks live in each crate's `benches/` directory:

```bash
cargo bench                # all benchmarks
cargo bench -p ferriq-state  # one crate
```

Python micro-benchmarks live in `ferriq-py/tests/benchmarks/`. For
performance PRs, include before and after Criterion output.

## CI

GitHub Actions (`.github/workflows/ci.yml`) runs formatting, clippy (with
`-D warnings`), build, tests, a coverage check and a dependency audit on
every push and PR to `main` or `develop`.
The docs site is built by `.github/workflows/docs.yml`
([details](documentation.md)).
