---
myst:
  html_meta:
    description: "Building quantum circuits in Ferriq: the fluent QuantumCircuit API, const-generic and dynamic builders, validation, and circuit visualization."
---

# Building circuits

Ferriq has three ways to build circuits, from the most convenient to the
most type-checked. All of them produce the same `Circuit` value that the simulator,
compiler, and backends consume.

## The fluent builder: `QuantumCircuit`

This is the place to start for most code. Gate methods chain, and errors
are recorded for later, so nothing panics partway through a chain:

```rust
use ferriq::QuantumCircuit;

let mut qc = QuantumCircuit::new(3);
qc.h(0)
  .cnot(0, 1)
  .rz(0.35, 1)
  .toffoli(0, 1, 2);

let circuit = qc.build().unwrap(); // errors surface here
assert_eq!(circuit.len(), 4);
```

Key inspection methods before/without building:

| Method | Returns |
|--------|---------|
| `num_qubits()` | Number of qubits |
| `len()` / `is_empty()` | Gate count |
| `depth()` | Circuit depth |
| `error()` | The first recorded builder error, if any |
| `to_ascii()` | ASCII-art rendering of the circuit |
| `circuit()` | Borrow of the underlying `Circuit` |

`QuantumCircuit` can also run a simulation itself. See
[Simulation](simulation.md).

## The const-generic builder: `CircuitBuilder<N>`

When the number of qubits is known at compile time, `CircuitBuilder<N>`
gives you typed qubit references, so out-of-range qubits are impossible to
even name:

```rust
use ferriq::prelude::*;

let mut builder = CircuitBuilder::<4>::new();
let [q0, q1, q2, q3] = builder.qubits();
builder.apply_gate(Arc::new(Hadamard), &[q0]).unwrap();
builder.qubit(5).unwrap_err(); // caught immediately, not at run time
let circuit = builder.build();
```

## The dynamic builder and raw `Circuit`

`DynamicCircuitBuilder` covers the case where the qubit count is only known
at run time, and `Circuit` itself exposes the lowest-level API:

```rust
use ferriq::prelude::*;

let mut circuit = Circuit::new(2);
circuit.add_gate(Arc::new(Hadamard), &[QubitId::new(0)])?;
circuit.add_gate(Arc::new(CNot), &[QubitId::new(0), QubitId::new(1)])?;
# Ok::<(), ferriq::QuantumError>(())
```

## Validation

`ferriq-core` ships a circuit validation module that checks structural
invariants (qubit bounds, gate arity, connectivity constraints where
applicable) before execution. The builders run these checks for you. If you
construct circuits by hand, run validation yourself, as
`ferriq-core/examples/circuit_validation.rs` shows.

## Visualization and debugging

- `qc.to_ascii()` or the `ascii_renderer` module draws a circuit as ASCII
  art (`ferriq-core/examples/ascii_circuit.rs`).
- `latex_renderer` writes circuit diagrams as LaTeX for papers.
- `bloch_sphere` draws single-qubit states
  (`ferriq-core/examples/bloch_sphere.rs`).
- The circuit debugger steps through a circuit gate by gate so you can
  inspect the state in between (`ferriq-core/examples/circuit_debugger.rs`).

## Importing OpenQASM 2

Circuits from other SDKs and from benchmark suites such as QASMBench and
MQT Bench are usually exchanged as OpenQASM 2.0. `ferriq::qasm` reads them:

```rust
use ferriq::qasm::parse_qasm2_file;
use ferriq::{Simulator, SimulatorConfig};

let program = parse_qasm2_file("adder_n4.qasm")?;
let result = Simulator::new(SimulatorConfig::default()).run(&program.circuit)?;
```

`QasmProgram` also holds the register layout and the program's `measure`
statements. `QuantumCircuit::from_qasm2(source)` gives you the fluent builder
directly.

In Python, `ferriq.parse_qasm` does the same, and `Circuit.from_qasm` returns
just the circuit:

```python
import ferriq

source = """OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
creg c[2];
h q[0];
cx q[0], q[1];
measure q -> c;
"""

program = ferriq.parse_qasm(source)
print(program.measurements)  # [(0, 0), (1, 1)]

result = ferriq.Simulator().run(program.circuit)
print(result.probabilities)  # [0.5, 0.0, 0.0, 0.5]
```

A program that can't be read raises `ferriq.QasmError`, a `ValueError` whose
message gives the line and column.

Every gate in `qelib1.inc` is supported. Gates Ferriq implements natively
(`h`, `cx`, `rz`, `u3`, `ccx`, `rzz`, ...) become that gate, and the rest
(`cu3`, `c3x`, `rccx`, ...) are expanded from their library definitions, as are
`gate` definitions in the program itself. Qubits are numbered across `qreg`s
in declaration order, with qubit 0 as the least significant bit, the same
convention Qiskit uses.

Not supported yet, and reported as an error with the line number: `reset`,
classically controlled `if`, gates after a qubit is measured, `opaque` gates,
`include` of files other than `qelib1.inc`, and OpenQASM 3.

The importer also rejects programs over fixed size limits, such as more than
65,536 qubits, so an untrusted file can't exhaust memory or stack.

## Serialization

Circuits serialize to and from JSON with `serde`. See the `serialization`
module and `ferriq-core/examples/circuit_serialization.rs`.

## Parameterized circuits

Rotation gates accept `f64` angles directly. For symbolic parameters that
you bind later (parameter sweeps, VQE), `ferriq-core` provides `Parameter`,
`ParameterId`, and a `ParameterRegistry`; see
`ferriq-core/examples/parameter_tracking.rs`.
