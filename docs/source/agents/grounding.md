---
myst:
  html_meta:
    description: "Patterns for grounding AI agent answers about quantum circuits in exact simulation with ferriq-mcp: check circuits, verify rewrites, quote computed values, and turn checks into tests."
    keywords: "grounding, AI agents, MCP, quantum circuit verification, check_state, check_equivalence, expectation value, ferriq-mcp"
---

# Grounding agent answers

An answer is grounded when every claim in it comes from something the agent
checked, not from what it expects to be true. For quantum circuits, the check
is a simulation. This page shows the patterns that matter most, with the
tool calls an agent makes through [ferriq-mcp](index.md) and what comes back.

The circuits are small on purpose. The same calls work up to 20 qubits, and
the mistakes they catch are the ones agents make in real code. Outputs are
shown as the tools return them, trimmed where noted.

## Check a circuit before presenting it

A user asks for a circuit that prepares (|00⟩ + i|11⟩)/√2. An agent will
often write the Bell circuit it knows well:

```text
OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
h q[0];
cx q[0],q[1];
```

Before answering, it calls `check_state` with the target. An amplitude is a
number or `[real, imag]`, and the tool normalizes the target:

```json
{"circuit": "...", "target": {"00": 1, "11": [0, 1]}}
```

```json
{
  "matches": false,
  "fidelity": 0.5,
  "global_phase": "-pi/4",
  "prepared_probabilities": {"00": 0.5, "11": 0.5},
  "target_probabilities": {"00": 0.5, "11": 0.5}
}
```

The probabilities agree, so a test that only samples the circuit would pass
it. The fidelity of 0.5 shows the phase is wrong. The agent adds `s q[0];`
after the Hadamard, checks again, and gets `"matches": true` with fidelity
1.0. Only then does it show the circuit.

**Why it grounds the answer:** the agent presents a circuit that a tool
confirmed, and it can say so: "Checked with Ferriq: fidelity 1.0 with the
target state."

## Verify a rewrite

Agents often simplify, transpile or rewrite circuits. The rewrite has to do
exactly what the original did. Say the agent replaces a `swap` with CNOTs
but uses two of them. It calls `check_equivalence` with the original as
`circuit_a` and the rewrite as `circuit_b`:

```text
// circuit_a                 // circuit_b
swap q[0],q[1];              cx q[0],q[1];
                             cx q[1],q[0];
```

```json
{
  "equivalent": false,
  "method": "full unitary",
  "counterexample": {
    "input": "10",
    "output_a": {"01": 1.0},
    "output_b": {"11": 1.0},
    "largest_amplitude_difference": 1.0,
    "same_probabilities": false
  },
  "hint": "The outputs differ in probability for this input.",
  "notes": []
}
```

The counterexample is a concrete input the agent can reason about: from
|10⟩, the swap gives |01⟩ but the rewrite gives |11⟩. With a third
`cx q[0],q[1];` the check returns:

```json
{"equivalent": true, "method": "full unitary", "certain": true, "global_phase": "0", "notes": []}
```

Up to 10 qubits, `"certain": true` means the full unitaries were compared, so
this is a proof for that circuit, not a spot check.

When a counterexample has `"same_probabilities": true`, the circuits differ
only in relative phases. Measuring in the computational basis can't tell
them apart, but anything that runs after the circuit can, so the rewrite is
still wrong.

## Quote computed numbers, not remembered ones

Ask an agent for ⟨XX⟩, ⟨YY⟩ and ⟨ZZ⟩ on a Bell state and it may answer
"all 1". One call to `expectation` settles it:

```json
{
  "circuit": "...",
  "observable": [
    {"pauli": "ZZ", "coeff": 1},
    {"pauli": "XX", "coeff": 1},
    {"pauli": "YY", "coeff": 1}
  ]
}
```

```json
{
  "expectation": 1.0,
  "terms": [
    {"pauli": "ZZ", "value": 1.0},
    {"pauli": "XX", "value": 1.0},
    {"pauli": "YY", "value": -1.0}
  ]
}
```

⟨YY⟩ is −1. The same goes for rotation conventions: after `ry(pi/3)` on
|0⟩, `expectation` with `Z` returns 0.5, which settles whether a gate's angle
means θ or θ/2.

Use `run_circuit` for exact probabilities and `expectation` for observables.
Both are exact, so the agent can quote them as values, not estimates.

## Give counts the user can reproduce

When the answer is about measurement counts, the agent calls `sample` with a
`seed`. The same call with the same seed gives the same counts, so the user
can rerun it and see the agent's numbers. If the program has `measure`
statements, the counts are over its classical bits. Otherwise every qubit is
measured.

For a statement about probabilities, `run_circuit` is better than `sample`,
because sampling adds noise that the exact result doesn't have.

## Preview noise with the right caveat

With the hardware group loaded, `run_noisy` samples a circuit with and
without a device noise preset and returns both sets of counts and the total
variation distance between them (0 means noise changed nothing, 1 means the
distributions don't overlap). `list_devices` lists the presets.

The presets approximate each device's published error rates. An agent should
present the result as a preview of how sensitive the circuit is to noise,
not as a prediction of what a particular machine will return today.

## Turn checks into tests

Once a circuit is right, the agent can keep it right. With the unit-tests
group loaded, `check_expectations` checks several expected behaviours at
once:

```json
{
  "circuit": "...",
  "expectations": [
    {"kind": "probabilities", "values": {"00": 0.5, "11": 0.5}},
    {"kind": "never", "bitstrings": ["01", "10"]}
  ]
}
```

```json
{
  "all_passed": true,
  "results": [
    {"kind": "probabilities", "passed": true, "largest_difference": 0.0},
    {"kind": "never", "passed": true, "nonzero": {}}
  ]
}
```

The kinds are `probabilities`, `never`, `state`, `expectation` and
`equivalent_to`. `write_test` turns the same expectations (without
`equivalent_to`) into a pytest file that needs only `ferriq` and `numpy`:

```python
import numpy as np

import ferriq

CIRCUIT = """OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
h q[0];
cx q[0],q[1];
"""


def test_bell():
    circuit = ferriq.Circuit.from_qasm(CIRCUIT)
    result = ferriq.Simulator().run(circuit)
    expected = np.zeros(4)
    expected[0b00] = 0.5
    expected[0b11] = 0.5
    assert np.allclose(result.probabilities, expected, atol=1e-06)
```

The tool returns the file as text. The agent shows it to the user, who
decides where to save it. From then on the check runs in the user's own test
suite, with or without an agent.

## Explain with real intermediate states

With the tutor group loaded, `step_through` returns the state after each gate
(up to 8 qubits and 60 statements), and `explain_gate` describes a gate in
plain words with its matrix. A tutoring agent can then walk a student
through a circuit using amplitudes Ferriq computed, rather than ones the
agent derived and might have got wrong.

## Report the limits

Grounding also means saying what wasn't checked. An agent should pass these
on rather than smooth them over:

- **Sampled equivalence.** From 11 to 20 qubits, `check_equivalence` tests
  12 random product states and returns `"certain": false`. A pass is strong
  evidence, not a proof.
- **Errors.** When a tool rejects a circuit (too many qubits, a parse error,
  an unsupported gate in a noisy run), the error says why. The agent should
  report it, or fix the input and call again, and never fill in a value by
  hand.
- **Measurements.** An equivalence check compares gates, not measurements,
  and its `notes` say when the measurements differ.

## A grounded workflow

Put together, a coding agent that writes a quantum circuit follows the same
few steps every time:

1. Write the circuit as OpenQASM 2.0.
2. Check it: `check_state` for a target state, or `check_equivalence`
   against the circuit it replaces.
3. If the check fails, read the counterexample, fix the circuit and check
   again.
4. Get any numbers the answer needs from `run_circuit`, `expectation` or
   `sample` with a seed.
5. In the answer, say what was checked and how, including any limit the tool
   reported.
6. If the user wants the behaviour kept, offer a test from `write_test`.
