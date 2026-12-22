---
myst:
  html_meta:
    description: "ferriq-mcp is an MCP server that gives AI agents Ferriq's exact quantum circuit simulator, so they can check circuits and answer with computed numbers. Install, configure and choose tool groups."
    keywords: "MCP, Model Context Protocol, AI agents, Claude Code, Claude Desktop, quantum circuits, OpenQASM, ferriq-mcp, grounding"
---

# Ferriq for AI agents

[ferriq-mcp](https://github.com/glanzz/ferriq-mcp) is a
[Model Context Protocol](https://modelcontextprotocol.io) (MCP) server that
puts Ferriq's simulator behind tools an AI agent can call. With it, an agent
can run the circuit it just wrote, compare it with the one it replaces, and
quote probabilities and expectation values that Ferriq computed, instead of
working them out in its head.

This section is for people who build or configure agents: coding assistants,
tutoring bots, research assistants, or your own agent loop.

## Why an agent needs a simulator

Language models write quantum code that parses and runs but does the wrong
thing. Phases, qubit ordering and rotation conventions are easy to get wrong,
and the mistake doesn't show until someone runs the circuit and looks
closely. An agent that reasons about the result instead of computing it will
state the wrong number with full confidence.

ferriq-mcp gives the agent a way to check before it answers:

- **Exact results.** Ferriq is an exact state-vector simulator, so a
  probability, amplitude or expectation value comes back as the true value
  for the circuit, not an estimate from samples.
- **Proof where it is possible.** Up to 10 qubits, `check_equivalence`
  compares the full unitary, so "equivalent" is a proof for that size, not a
  guess.
- **A counterexample when it fails.** A failed check names the input that
  breaks the circuit and shows both outputs, so the agent can fix the
  circuit instead of starting over.
- **Local and private.** The server runs on the user's machine over stdio
  and makes no network calls. Circuits and results never leave the machine.

[Grounding agent answers](grounding.md) walks through the patterns, with
the calls and what comes back.

## Install

ferriq-mcp needs Python 3.10 or later and is on PyPI. The simplest way to
run it is with [uv](https://docs.astral.sh/uv/), which downloads it on first
use:

```bash
uvx ferriq-mcp --help
```

It installs Ferriq from PyPI as a dependency. On macOS that means building
Ferriq from source until the macOS wheels are published, so install Rust
first ([Installation](../getting-started/installation.md) has the details).

### Claude Code

```bash
claude mcp add ferriq -- uvx ferriq-mcp
```

Claude Code names the tools `mcp__ferriq__<tool>`, for example
`mcp__ferriq__check_state`.

### Claude Desktop, Cursor and other `mcpServers` clients

```json
{
  "mcpServers": {
    "ferriq": {
      "command": "uvx",
      "args": ["ferriq-mcp"]
    }
  }
}
```

### VS Code

In `.vscode/mcp.json`:

```json
{
  "servers": {
    "ferriq": {
      "command": "uvx",
      "args": ["ferriq-mcp"]
    }
  }
}
```

### As a plugin with skills

The ferriq-mcp repository is also a plugin that bundles the server with five
skills, one per tool group. A skill tells the agent when to reach for its
tools and how to read the answers.

```bash
claude plugin marketplace add glanzz/ferriq-mcp
claude plugin install ferriq@ferriq
```

For Gemini CLI:

```bash
gemini extensions install https://github.com/glanzz/ferriq-mcp
```

The plugin starts `uvx ferriq-mcp==0.1.0 --tools all`, so every tool group
is loaded. The [ferriq-mcp README](https://github.com/glanzz/ferriq-mcp#install-as-a-plugin)
covers other agents that read `SKILL.md` files.

### Your own agent

Any MCP client can start the server over stdio. With the
[MCP Python SDK](https://github.com/modelcontextprotocol/python-sdk)
(`pip install mcp`):

```{code-block} python
import asyncio

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

BELL = """OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
h q[0];
cx q[0],q[1];
"""


async def main():
    server = StdioServerParameters(command="uvx", args=["ferriq-mcp"])
    async with stdio_client(server) as (read, write):
        async with ClientSession(read, write) as session:
            await session.initialize()
            tools = await session.list_tools()
            print([t.name for t in tools.tools])
            result = await session.call_tool(
                "check_state",
                {"circuit": BELL, "target": {"00": 1, "11": 1}},
            )
            print(result.content[0].text)


asyncio.run(main())
```

Pass the tool list from `list_tools` to your model as its tools, and send
each tool call it makes to `call_tool`. The server also sends short
instructions when the session starts (the circuit format, the bit order, and
a reminder to check circuits before presenting them). Most clients add
these to the model's context for you.

## Tool groups

Agents choose tools worse when they have too many to pick from, so the
tools come in groups and only two groups load by default.

| Group | Tools | Loaded by default |
|---|---|---|
| verify | `check_equivalence`, `check_state` | yes |
| simulate | `run_circuit`, `sample`, `expectation`, `inspect_circuit` | yes |
| hardware | `list_devices`, `run_noisy` | no |
| tutor | `step_through`, `explain_gate` | no |
| unit-tests | `check_expectations`, `write_test` | no |

Choose groups with `--tools` or the `FERRIQ_MCP_TOOLS` environment variable.
`--tools all` loads all 12 tools.

```bash
claude mcp add ferriq -- uvx ferriq-mcp --tools verify,simulate,unit-tests
```

Load only what your agent's job needs. A coding assistant that writes
circuits wants `verify` and `simulate`. A tutoring bot adds `tutor`. An
agent that maintains a test suite adds `unit-tests`.

### What each tool does

| Tool | Use it to | Returns |
|---|---|---|
| `check_state` | Confirm a circuit prepares a target state from \|0...0⟩ | `matches`, `fidelity`, the global phase, and the prepared and target probabilities |
| `check_equivalence` | Confirm a rewrite does the same as the original | `equivalent`, the method, whether the answer is certain, or a counterexample with both outputs |
| `run_circuit` | Get the exact final state | The most likely bit strings with their probabilities, and amplitudes on request (10 qubits at most) |
| `sample` | Get measurement counts | Counts over the program's classical bits, repeatable with a `seed` |
| `expectation` | Get the value of an observable | The total for a sum of Pauli strings, and each term's value |
| `inspect_circuit` | Describe a circuit without running it | Qubit and gate counts, depth, registers, measurements and an ASCII drawing |
| `list_devices` | See the noise presets | Device names and sizes |
| `run_noisy` | Preview how noise changes the result | Ideal and noisy counts, and the total variation distance between them |
| `step_through` | Explain a circuit one gate at a time | The state after each statement (8 qubits at most) |
| `explain_gate` | Explain a gate | A plain description and, for small gates, its matrix |
| `check_expectations` | Check a circuit against several expectations at once | A pass or fail for each expectation |
| `write_test` | Turn expectations into a pytest file | Test code as text, which needs only `ferriq` and `numpy` |

## Conventions and limits

Tell your agent about these, or load the skills, which already say them.

- Circuits are OpenQASM 2.0 text. From Qiskit, export with
  `qiskit.qasm2.dumps(circuit)`.
- Bit strings and Pauli strings put qubit 0 on the right, as Qiskit does.
  `"IZ"` is Z on qubit 0, and `"01"` means qubit 0 is 1.
- Each call handles up to 20 qubits (8 for `step_through`), 100,000 shots,
  and programs up to 200,000 characters.
- `check_equivalence` is exact up to 10 qubits. From 11 to 20 qubits it runs
  both circuits on 12 random product states and reports `"certain": false`.
  An agent should say so when it reports that result.
- Measurements are not part of an equivalence check. A note says when the
  two circuits measure differently.
- Noisy runs support one- and two-qubit gates. Decompose `ccx` and other
  larger gates first.
- The tools read circuits as data and never run code from a request.
  `write_test` returns code as text and writes nothing to disk.

## Prompting the agent

The skills carry this advice already. If your agent doesn't use skills, a
few lines in its system prompt do the same job:

```text
You have Ferriq tools that simulate quantum circuits exactly.
- Before you present a circuit, check it with check_state (for a target
  state) or check_equivalence (for a rewrite). If the check fails, fix the
  circuit and check again.
- Take every probability, amplitude, count and expectation value in your
  answer from a tool result. Don't compute them by hand.
- Bit strings put qubit 0 on the right.
- If a tool returns an error or "certain": false, say so in your answer.
- When you show sampled counts, pass a seed and mention it.
```

## How well it works

ferriq-mcp ships with an offline evaluation of 200 tasks that cover single
tools, multi-step workflows, broken input, large circuits, and prompts
written to tempt an agent into overclaiming. The dataset is public on
[Hugging Face](https://huggingface.co/datasets/bhargavcn/ferriq-mcp-evals),
and the harness and scoring scripts are in the ferriq-mcp repository.

In the latest published run, every case got correct arguments, every
circuit the agent wrote passed its state check, and the agent chose the
right tool 90% of the time. An LLM judge scored groundedness at 0.96,
calibration against the tools' stated limits at 0.99, and numeric accuracy
at 0.95. The [evaluation section of the ferriq-mcp README](https://github.com/glanzz/ferriq-mcp#evaluation)
has the full tables and the mistakes the run caught. Because the tasks
don't change, you can run them against your own agent or model and compare
the scores directly.
