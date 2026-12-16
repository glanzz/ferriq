---
myst:
  html_meta:
    description: "Ferriq tutorials: quantum error correction with a repetition code, spin-chain dynamics, error mitigation and random circuit sampling, in Python."
---

# Tutorials

Each tutorial is one page of Python you can paste into a file or a notebook
and run. They need only Ferriq and NumPy:

```bash
pip install ferriq
```

The pages follow topics that come up often in quantum computing news and
courses, at a size that runs in a few seconds on a laptop.

| Tutorial | What you build |
|----------|----------------|
| [Error correction with a repetition code](repetition-code.md) | A three-qubit code that finds and fixes bit flips |
| [Spin-chain dynamics](spin-chain-dynamics.md) | A Trotterized Ising model, checked against the exact answer |
| [Error mitigation](error-mitigation.md) | Readout correction and zero-noise extrapolation |
| [Random circuit sampling](random-circuit-sampling.md) | Cross-entropy benchmarking and how noise lowers it |

Shot counts in these pages come from random sampling, so your numbers will
differ a little from the ones shown.

```{toctree}
:hidden:

repetition-code
spin-chain-dynamics
error-mitigation
random-circuit-sampling
```
