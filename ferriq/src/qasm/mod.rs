//! OpenQASM 2.0 import.
//!
//! Most published benchmark suites (QASMBench, MQT Bench) and most other
//! quantum SDKs exchange circuits as OpenQASM 2.0. This module reads such a
//! program into a Ferriq [`Circuit`] so it can be simulated directly.
//!
//! ```
//! use ferriq::qasm::parse_qasm2;
//! use ferriq::{Simulator, SimulatorConfig};
//!
//! let program = parse_qasm2(
//!     r#"
//!     OPENQASM 2.0;
//!     include "qelib1.inc";
//!     qreg q[2];
//!     creg c[2];
//!     h q[0];
//!     cx q[0], q[1];
//!     measure q -> c;
//!     "#,
//! )
//! .unwrap();
//!
//! assert_eq!(program.circuit.num_qubits(), 2);
//! assert_eq!(program.measurements.len(), 2);
//! let result = Simulator::new(SimulatorConfig::default())
//!     .run(&program.circuit)
//!     .unwrap();
//! assert_eq!(result.num_qubits(), 2);
//! ```
//!
//! # What is supported
//!
//! - `qreg`, `creg`, several registers of each kind (qubits are numbered in
//!   declaration order)
//! - `include "qelib1.inc";` with every gate in the standard library. Gates
//!   that Ferriq implements natively (`h`, `cx`, `rz`, `u3`, `ccx`, `rzz`, ...)
//!   become that gate; the rest (`cu3`, `c3x`, `rccx`, ...) are expanded from
//!   their library definitions.
//! - The built-in `U` and `CX`, and `gate` definitions of your own
//! - Parameter expressions with `pi`, `+ - * / ^`, and `sin`, `cos`, `tan`,
//!   `exp`, `ln`, `sqrt`
//! - Register broadcasting (`h q;`, `cx a, b;`, `measure q -> c;`)
//! - `barrier` (ignored, since it does not change the state)
//! - `measure` at the end of the circuit. Measurements are returned in
//!   [`QasmProgram::measurements`]; the [`Circuit`] itself holds the gates.
//!
//! # What is not supported yet
//!
//! These produce a [`QasmError`] that names the line, rather than a circuit
//! that silently differs from the program:
//!
//! - `reset`, classically controlled `if`, and gates after a qubit is measured
//! - `opaque` gates (they have no definition to simulate)
//! - `include` of any file other than `qelib1.inc`
//! - OpenQASM 3
//!
//! # Untrusted input
//!
//! The importer is safe to run on files you did not write. It never reads any
//! file but the one you pass (`include` accepts only the built-in
//! `qelib1.inc`), and it rejects programs that would take unbounded memory or
//! time with a [`QasmError`] instead of crashing:
//!
//! - more than [`MAX_QUBITS`] qubits or [`MAX_CLBITS`] classical bits
//! - more than [`MAX_OPERATIONS`] gates once every definition is expanded, or
//!   more than [`MAX_GATE_EXPANSIONS`] gate expansions in total (a few nested
//!   definitions can otherwise ask for 2^60 gates)
//! - parameter expressions nested more than [`MAX_EXPRESSION_DEPTH`] deep or
//!   larger than [`MAX_EXPRESSION_NODES`] terms
//!
//! Simulating the circuit has limits of its own: `Simulator::run` refuses a
//! circuit with more qubits than the available memory can hold.

mod lexer;
mod parser;

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use ferriq_core::{Circuit, QubitId};

/// The most qubits, over all `qreg` declarations, that a program may declare.
pub const MAX_QUBITS: usize = 1 << 16;
/// The most classical bits, over all `creg` declarations, that a program may declare.
pub const MAX_CLBITS: usize = 1 << 16;
/// The most gates a program may expand to.
pub const MAX_OPERATIONS: usize = 4_000_000;
/// The most gate expansions (uses of any gate, at any level of a definition)
/// that reading a program may take.
pub const MAX_GATE_EXPANSIONS: usize = 50_000_000;
/// The deepest a parameter expression may nest, counting parentheses, unary
/// signs, function calls and powers.
pub const MAX_EXPRESSION_DEPTH: usize = 64;
/// The most operators, function calls and signs one parameter expression may hold.
pub const MAX_EXPRESSION_NODES: usize = 1024;

/// A circuit read from an OpenQASM 2.0 program, with its register layout and
/// measurements.
#[derive(Debug, Clone)]
pub struct QasmProgram {
    /// The gates of the program, on `qregs` flattened in declaration order
    pub circuit: Circuit,
    /// Quantum registers in declaration order
    pub qregs: Vec<Register>,
    /// Classical registers in declaration order
    pub cregs: Vec<Register>,
    /// Total number of classical bits across all `creg`s
    pub num_clbits: usize,
    /// Every `measure`, in program order, as flat qubit and clbit indices
    pub measurements: Vec<Measurement>,
}

/// A named register and where its bits start in the flat numbering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    /// Register name as written in the program
    pub name: String,
    /// Number of bits in the register
    pub size: usize,
    /// Flat index of the register's first bit
    pub offset: usize,
}

/// One `measure` of a qubit into a classical bit (flat indices).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measurement {
    /// Flat qubit index
    pub qubit: usize,
    /// Flat classical bit index
    pub clbit: usize,
}

/// An error in an OpenQASM program, with the position it was found at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QasmError {
    /// 1-based line number (0 when the error is not tied to a position)
    pub line: usize,
    /// 1-based column number (0 when the error is not tied to a position)
    pub col: usize,
    /// What went wrong
    pub message: String,
}

impl QasmError {
    pub(crate) fn new(line: usize, col: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            col,
            message: message.into(),
        }
    }
}

impl fmt::Display for QasmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "line {}, column {}: {}", self.line, self.col, self.message)
        }
    }
}

impl std::error::Error for QasmError {}

/// Parse an OpenQASM 2.0 program into a [`QasmProgram`].
pub fn parse_qasm2(source: &str) -> Result<QasmProgram, QasmError> {
    build(source, true)
}

/// Read and parse an OpenQASM 2.0 file.
pub fn parse_qasm2_file(path: impl AsRef<Path>) -> Result<QasmProgram, QasmError> {
    let path = path.as_ref();
    let source = std::fs::read_to_string(path)
        .map_err(|e| QasmError::new(0, 0, format!("could not read {}: {e}", path.display())))?;
    parse_qasm2(&source)
}

fn build(source: &str, native: bool) -> Result<QasmProgram, QasmError> {
    let lowered = parser::lower(source, native)?;
    if lowered.num_qubits == 0 {
        return Err(QasmError::new(0, 0, "the program declares no qubits (no qreg)"));
    }
    let mut circuit = Circuit::with_capacity(lowered.num_qubits, lowered.ops.len());
    for (gate, qubits) in lowered.ops {
        let qubits: Vec<QubitId> = qubits.into_iter().map(QubitId::new).collect();
        circuit.add_gate(Arc::clone(&gate), &qubits).map_err(|e| {
            QasmError::new(0, 0, format!("could not add gate '{}': {e}", gate.name()))
        })?;
    }
    Ok(QasmProgram {
        circuit,
        qregs: lowered.qregs,
        cregs: lowered.cregs,
        num_clbits: lowered.num_clbits,
        measurements: lowered.measurements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{QuantumCircuit, Simulator, SimulatorConfig};
    use ferriq_core::Complex64;

    const HEADER: &str = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\n";

    fn state_of(program: &QasmProgram) -> Vec<Complex64> {
        Simulator::new(SimulatorConfig::default())
            .run(&program.circuit)
            .unwrap()
            .state
            .to_dense_vec()
    }

    /// True when `a` and `b` are the same state up to a global phase.
    fn same_up_to_phase(a: &[Complex64], b: &[Complex64]) -> bool {
        let k = (0..a.len())
            .max_by(|&i, &j| a[i].norm().partial_cmp(&a[j].norm()).unwrap())
            .unwrap();
        if b[k].norm() < 1e-12 {
            return false;
        }
        let phase = a[k] / b[k];
        if (phase.norm() - 1.0).abs() > 1e-9 {
            return false;
        }
        a.iter().zip(b).all(|(x, y)| (x - y * phase).norm() < 1e-9)
    }

    /// Spread the all-zeros state over many basis states so that gate
    /// differences (including qubit order and relative phases) show up.
    fn scramble(n: usize, seed: f64) -> String {
        let mut s = String::new();
        for k in 0..n {
            let a = seed + 0.37 * k as f64;
            s += &format!("ry({}) q[{k}];\nrz({}) q[{k}];\n", 0.4 + a, 1.1 + 2.0 * a);
        }
        for k in 0..n - 1 {
            s += &format!("cx q[{k}], q[{}];\n", k + 1);
        }
        for k in 0..n {
            s += &format!("rx({}) q[{k}];\n", 0.7 + seed * (k as f64 + 1.0));
        }
        s
    }

    /// Check that the native gate Ferriq emits for `call` matches the
    /// gate's qelib1 definition, expanded down to U and CX.
    fn assert_native_matches_definition(call: &str, n: usize) {
        for seed in [0.0, 0.9, 2.3] {
            let src = format!("{HEADER}qreg q[{n}];\n{}{call}\n", scramble(n, seed));
            let native = build(&src, true).unwrap();
            let expanded = build(&src, false).unwrap();
            assert!(
                same_up_to_phase(&state_of(&native), &state_of(&expanded)),
                "native gate differs from qelib1 definition for `{call}` (seed {seed})"
            );
        }
    }

    #[test]
    fn native_gates_match_their_qelib1_definitions() {
        let cases = [
            ("u3(0.3, 1.2, -0.7) q[1];", 3),
            ("u(0.3, 1.2, -0.7) q[1];", 3),
            ("u2(0.4, -1.3) q[0];", 3),
            ("u1(0.9) q[2];", 3),
            ("p(-0.6) q[2];", 3),
            ("id q[0];", 3),
            ("u0(1.0) q[0];", 3),
            ("x q[0];", 3),
            ("y q[1];", 3),
            ("z q[2];", 3),
            ("h q[1];", 3),
            ("s q[0];", 3),
            ("sdg q[0];", 3),
            ("t q[2];", 3),
            ("tdg q[2];", 3),
            ("rx(0.8) q[1];", 3),
            ("ry(-1.7) q[1];", 3),
            ("rz(2.2) q[1];", 3),
            ("sx q[0];", 3),
            ("sxdg q[0];", 3),
            ("cx q[2], q[0];", 3),
            ("cz q[0], q[2];", 3),
            ("cy q[2], q[1];", 3),
            ("swap q[0], q[2];", 3),
            ("ch q[1], q[0];", 3),
            ("ccx q[2], q[0], q[1];", 3),
            ("ccz q[0], q[1], q[2];", 3),
            ("cswap q[1], q[2], q[0];", 3),
            ("crx(0.7) q[2], q[0];", 3),
            ("cry(-1.1) q[0], q[2];", 3),
            ("crz(1.9) q[1], q[0];", 3),
            ("cu1(0.5) q[2], q[1];", 3),
            ("cp(-2.5) q[0], q[1];", 3),
            ("rxx(0.9) q[0], q[2];", 3),
            ("rzz(1.4) q[2], q[1];", 3),
        ];
        for (call, n) in cases {
            assert_native_matches_definition(call, n);
        }
    }

    fn probability(program: &QasmProgram, index: usize) -> f64 {
        state_of(program)[index].norm_sqr()
    }

    #[test]
    fn multi_controlled_gates_from_the_library() {
        // Controls all set: the target flips, giving |1111> (index 15 in
        // either bit order).
        let on = parse_qasm2(&format!(
            "{HEADER}qreg q[4];\nx q[0]; x q[1]; x q[2];\nc3x q[0], q[1], q[2], q[3];\n"
        ))
        .unwrap();
        assert!((probability(&on, 15) - 1.0).abs() < 1e-9);

        // One control clear: nothing happens (q1 and q2 set is index 6 in
        // either bit order).
        let off = parse_qasm2(&format!(
            "{HEADER}qreg q[4];\nx q[1]; x q[2];\nc3x q[0], q[1], q[2], q[3];\n"
        ))
        .unwrap();
        assert!((probability(&off, 6) - 1.0).abs() < 1e-9);

        let c4x =
            parse_qasm2(&format!("{HEADER}qreg q[5];\nx q;\nc4x q[0], q[1], q[2], q[3], q[4];\n"))
                .unwrap();
        // All five set, then the target flips back off: only q[4] is clear.
        let all_but_last = state_of(&c4x)
            .iter()
            .enumerate()
            .find(|(_, a)| a.norm_sqr() > 0.5)
            .map(|(i, _)| i)
            .unwrap();
        assert_eq!(all_but_last.count_ones(), 4);
    }

    #[test]
    fn bell_state_through_the_fluent_api() {
        let qc = QuantumCircuit::from_qasm2(&format!(
            "{HEADER}qreg q[2];\ncreg c[2];\nh q[0];\ncx q[0], q[1];\nmeasure q -> c;\n"
        ))
        .unwrap();
        let counts = qc.simulate_with_shots(500).unwrap().measurements.unwrap();
        assert_eq!(counts.total_shots(), 500);
        assert_eq!(counts.get("01") + counts.get("10"), 0);
    }

    #[test]
    fn qiskit_style_program_with_custom_gate() {
        // The shape qiskit.qasm2.dumps produces for a gate outside qelib1
        let src = r#"
            OPENQASM 2.0;
            include "qelib1.inc";
            gate rzx(param0) q0,q1 { h q1; cx q0,q1; rz(param0) q1; cx q0,q1; h q1; }
            qreg q[2];
            creg c[2];
            h q[0];
            rzx(pi/4) q[0],q[1];
            barrier q[0],q[1];
            measure q[0] -> c[0];
            measure q[1] -> c[1];
        "#;
        let program = parse_qasm2(src).unwrap();
        assert_eq!(program.circuit.len(), 6);
        assert_eq!(
            program.measurements,
            vec![
                Measurement { qubit: 0, clbit: 0 },
                Measurement { qubit: 1, clbit: 1 }
            ]
        );
    }

    #[test]
    fn registers_are_flattened_in_declaration_order() {
        let program = parse_qasm2(&format!(
            "{HEADER}qreg a[2];\nqreg b[3];\ncreg c[3];\ncreg d[2];\nx b[1];\ncx a, b[0:0];\n"
        ));
        // Slices are not OpenQASM 2; check the error, then the valid form
        assert!(program.is_err());

        let program = parse_qasm2(&format!(
            "{HEADER}qreg a[2];\nqreg b[3];\ncreg c[3];\ncreg d[2];\nx b[1];\nmeasure a -> d;\nmeasure b -> c;\n"
        ))
        .unwrap();
        assert_eq!(program.circuit.num_qubits(), 5);
        assert_eq!(program.num_clbits, 5);
        assert_eq!(program.qregs[1].offset, 2);
        let qubits: Vec<usize> = program
            .circuit
            .operations()
            .map(|op| op.qubits()[0].index())
            .collect();
        assert_eq!(qubits, vec![3]);
        assert_eq!(program.measurements[0], Measurement { qubit: 0, clbit: 3 });
        assert_eq!(program.measurements[4], Measurement { qubit: 4, clbit: 2 });
    }

    #[test]
    fn broadcasting_over_registers() {
        let program =
            parse_qasm2(&format!("{HEADER}qreg a[3];\nqreg b[3];\nh a;\ncx a, b;\ncz a[0], b;\n"))
                .unwrap();
        assert_eq!(program.circuit.len(), 9);
        let pairs: Vec<Vec<usize>> = program
            .circuit
            .operations()
            .skip(3)
            .map(|op| op.qubits().iter().map(|q| q.index()).collect())
            .collect();
        assert_eq!(
            pairs,
            vec![
                vec![0, 3],
                vec![1, 4],
                vec![2, 5],
                vec![0, 3],
                vec![0, 4],
                vec![0, 5]
            ]
        );
    }

    #[test]
    fn builtin_gates_without_qelib1() {
        let program =
            parse_qasm2("OPENQASM 2.0;\nqreg q[2];\nU(pi/2, 0, pi) q[0];\nCX q[0], q[1];\n")
                .unwrap();
        assert_eq!(program.circuit.len(), 2);
        let state = state_of(&program);
        assert!((state[0].norm_sqr() - 0.5).abs() < 1e-9);
        assert!((state[3].norm_sqr() - 0.5).abs() < 1e-9);
    }

    fn error_of(src: &str) -> QasmError {
        parse_qasm2(src).unwrap_err()
    }

    #[test]
    fn unsupported_features_are_reported_with_their_line() {
        let e = error_of(&format!("{HEADER}qreg q[1];\ncreg c[1];\nreset q[0];\n"));
        assert_eq!(e.line, 5);
        assert!(e.message.contains("reset"));

        let e = error_of(&format!("{HEADER}qreg q[1];\ncreg c[1];\nif (c == 1) x q[0];\n"));
        assert!(e.message.contains("if"));

        let e =
            error_of(&format!("{HEADER}qreg q[1];\ncreg c[1];\nmeasure q[0] -> c[0];\nh q[0];\n"));
        assert_eq!(e.line, 6);
        assert!(e.message.contains("after it was measured"), "{e}");

        let e = error_of(&format!("{HEADER}opaque magic a;\nqreg q[1];\nmagic q[0];\n"));
        assert!(e.message.contains("opaque"));

        let e = error_of("OPENQASM 2.0;\ninclude \"other.inc\";\n");
        assert!(e.message.contains("other.inc"));

        let e = error_of("OPENQASM 3.0;\nqubit[2] q;\n");
        assert!(e.message.contains("OpenQASM 2"), "{e}");
    }

    #[test]
    fn mistakes_are_reported_clearly() {
        let cases = [
            ("qreg q[2];\nfoo q[0];\n", "unknown gate 'foo'"),
            ("qreg q[2];\nh r[0];\n", "unknown quantum register 'r'"),
            ("qreg q[2];\nh q[2];\n", "out of range"),
            ("qreg q[2];\ncx q[0], q[0];\n", "more than once"),
            ("qreg q[2];\nrz q[0];\n", "takes 1 parameter"),
            ("qreg q[2];\ncx q[0];\n", "acts on 2 qubit"),
            ("qreg q[2];\nqreg r[3];\ncx q, r;\n", "same size"),
            ("qreg q[2];\nrz(theta) q[0];\n", "unknown name 'theta'"),
            ("qreg q[2];\nrz(ln(0)) q[0];\n", "evaluates to"),
            ("qreg q[2];\nqreg q[1];\n", "already declared"),
            ("qreg q[0];\n", "size 0"),
            ("gate g a { foo a; }\n", "defined before"),
            ("gate g a { h b; }\n", "not a qubit"),
            ("gate g a { h a; }\ngate g a { x a; }\n", "already defined"),
            ("qreg q[1];\nh q[0]\n", "expected ';'"),
            ("qreg q[2];\ncreg c[3];\nmeasure q -> c;\n", "cannot measure"),
            ("", "no qubits"),
            ("qreg q[1];\n;\n", "expected a statement, found ';'"),
            ("include q;\n", "expected a file name in quotes, found 'q'"),
            ("qreg q[1.5];\n", "expected a whole number, found number 1.5"),
            ("qreg 5[1];\n", "expected a name, found number 5"),
            ("qreg \"x\"[1];\n", "expected a name, found string \"x\""),
            ("qreg q[1];\nh", "expected a name, found end of input"),
            ("qreg q[1];\nrz(;) q[0];\n", "expected a number or expression"),
            ("qreg q[1];\nOPENQASM 2.0;\n", "first statement"),
            ("qreg q[2];\ncreg c[1];\nmeasure q -> c[0];\n", "two whole registers"),
            ("gate U a { }\n", "built in"),
            ("gate g a, a { }\n", "lists qubit 'a' twice"),
            ("gate g a { h a[0]; }\n", "cannot be indexed"),
            ("gate g a { rz a; }\n", "takes 1 parameter"),
            ("gate g a { cx a; }\n", "acts on 2 qubit"),
            ("gate g a, b { cx a, a; }\n", "uses 'a' more than once"),
        ];
        for (body, expected) in cases {
            let e = error_of(&format!("{HEADER}{body}"));
            assert!(e.to_string().contains(expected), "`{body}` gave `{e}`, wanted `{expected}`");
        }
    }

    #[test]
    fn header_and_literal_edge_cases() {
        let e = error_of("OPENQASM two;\nqreg q[1];\n");
        assert!(e.message.contains("expected a version number"), "{e}");

        let e = error_of("OPENQASM 2.0;\ninclude \"qelib1\n.inc\";\n");
        assert!(e.message.contains("unterminated string"), "{e}");

        // Unary plus, and a header-less program using only built-ins
        let program = parse_qasm2("qreg q[1];\nU(+pi, 0, +pi) q[0];\n").unwrap();
        assert!((probability(&program, 1) - 1.0).abs() < 1e-9);

        // Including the library twice is harmless
        let program =
            parse_qasm2(&format!("{HEADER}include \"qelib1.inc\";\nqreg q[1];\nx q[0];\n"))
                .unwrap();
        assert_eq!(program.circuit.len(), 1);
    }

    #[test]
    fn redefining_a_library_gate_uses_the_new_definition() {
        let program =
            parse_qasm2(&format!("{HEADER}gate h a {{ x a; }}\nqreg q[1];\nh q[0];\n")).unwrap();
        // h now means x, expanded through u3
        assert!((probability(&program, 1) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn gate_definitions_with_parameter_expressions() {
        let program = parse_qasm2(&format!(
            "{HEADER}gate twice(theta) a, b {{ ry(2*theta) a; cx a, b; barrier a, b; }}\n\
             qreg q[2];\ntwice(pi/4) q[0], q[1];\n"
        ))
        .unwrap();
        assert_eq!(program.circuit.len(), 2);
        let state = state_of(&program);
        assert!((state[0].norm_sqr() - 0.5).abs() < 1e-9);
        assert!((state[3].norm_sqr() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn file_errors_and_display() {
        let e = parse_qasm2_file("/nonexistent/file.qasm").unwrap_err();
        assert_eq!(e.line, 0);
        assert!(e.to_string().starts_with("could not read"));

        let e = QasmError::new(3, 4, "boom");
        assert_eq!(e.to_string(), "line 3, column 4: boom");
    }

    #[test]
    fn reads_a_file_from_disk() {
        let dir = std::env::temp_dir().join(format!("ferriq-qasm-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bell.qasm");
        std::fs::write(&path, format!("{HEADER}qreg q[2];\nh q[0];\ncx q[0],q[1];\n")).unwrap();
        let program = parse_qasm2_file(&path).unwrap();
        assert_eq!(program.circuit.len(), 2);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    // Hostile input: each of these used to crash the process (stack overflow or
    // a failed allocation) or run without bound. Now each is a clean error.

    #[test]
    fn rejects_registers_past_the_qubit_and_bit_limits() {
        let e = error_of("OPENQASM 2.0;\nqreg q[1000000000000];\n");
        assert!(e.message.contains("65536 qubits"), "{e}");
        let e = error_of("OPENQASM 2.0;\nqreg a[60000];\nqreg b[6000];\n");
        assert!(e.message.contains("register 'b'"), "{e}");
        let e = error_of("OPENQASM 2.0;\ncreg c[100000];\n");
        assert!(e.message.contains("classical bits"), "{e}");
        // Exactly at the limit is fine
        let p = parse_qasm2(&format!("OPENQASM 2.0;\nqreg q[{MAX_QUBITS}];\n")).unwrap();
        assert_eq!(p.circuit.num_qubits(), MAX_QUBITS);
    }

    #[test]
    fn rejects_deeply_nested_expressions() {
        let parens = format!(
            "OPENQASM 2.0;\nqreg q[1];\nU({}0{},0,0) q[0];\n",
            "(".repeat(100_000),
            ")".repeat(100_000)
        );
        assert!(error_of(&parens).message.contains("nested more than"));
        let signs = format!("OPENQASM 2.0;\nqreg q[1];\nU({}1,0,0) q[0];\n", "-".repeat(100_000));
        assert!(error_of(&signs).message.contains("nested more than"));
        let powers = format!("OPENQASM 2.0;\nqreg q[1];\nU(2{},0,0) q[0];\n", "^2".repeat(100_000));
        assert!(error_of(&powers).message.contains("nested more than"));
        let calls = format!(
            "OPENQASM 2.0;\nqreg q[1];\nU({}0{},0,0) q[0];\n",
            "sin(".repeat(100_000),
            ")".repeat(100_000)
        );
        assert!(error_of(&calls).message.contains("nested more than"));
        // Moderate nesting still works
        let ok = format!(
            "OPENQASM 2.0;\nqreg q[1];\nU({}pi{},0,0) q[0];\n",
            "(".repeat(30),
            ")".repeat(30)
        );
        parse_qasm2(&ok).unwrap();
    }

    #[test]
    fn rejects_huge_expressions() {
        let chain = format!("OPENQASM 2.0;\nqreg q[1];\nU(1{},0,0) q[0];\n", "+1".repeat(100_000));
        assert!(error_of(&chain).message.contains("operations"));
        let in_definition = format!(
            "OPENQASM 2.0;\nqreg q[1];\ngate g(t) a {{ U(t{},0,0) a; }}\n",
            "*t".repeat(100_000)
        );
        assert!(error_of(&in_definition).message.contains("operations"));
        // The count restarts for each expression
        let many = format!(
            "OPENQASM 2.0;\nqreg q[1];\nU(1{0},1{0},1{0}) q[0];\n",
            "+1".repeat(MAX_EXPRESSION_NODES)
        );
        parse_qasm2(&many).unwrap();
    }

    fn doubling_definitions(innermost: &str, levels: usize) -> String {
        let mut src = format!("OPENQASM 2.0;\nqreg q[1];\ngate g0 a {{ {innermost} }}\n");
        for i in 1..levels {
            src += &format!("gate g{i} a {{ g{0} a; g{0} a; }}\n", i - 1);
        }
        src += &format!("g{} q[0];\n", levels - 1);
        src
    }

    #[test]
    fn rejects_definitions_that_expand_to_too_many_gates() {
        let e = error_of(&doubling_definitions("U(0,0,0) a;", 40));
        assert!(
            e.message
                .contains(&format!("more than {MAX_OPERATIONS} gates")),
            "{e}"
        );
        // Definitions that expand to nothing still count
        let e = error_of(&doubling_definitions("", 40));
        assert!(e.message.contains("expand more than"), "{e}");
        // A modest version of the same thing is fine
        let p = parse_qasm2(&doubling_definitions("U(0,0,0) a;", 10)).unwrap();
        assert_eq!(p.circuit.len(), 512);
    }

    #[test]
    fn rejects_broadcasts_past_the_gate_limit() {
        let mut src = String::from("OPENQASM 2.0;\nqreg q[65536];\n");
        for _ in 0..(MAX_OPERATIONS / 65536 + 1) {
            src += "U(0,0,0) q;\n";
        }
        assert!(error_of(&src).message.contains("gates"));
    }

    #[test]
    fn only_the_built_in_library_can_be_included() {
        for path in [
            "../../etc/passwd",
            "/etc/passwd",
            "qelib1.inc/../x",
            "QELIB1.INC",
        ] {
            let e = error_of(&format!("OPENQASM 2.0;\ninclude \"{path}\";\n"));
            assert!(e.message.contains("only qelib1.inc is built in"), "{path}: {e}");
        }
    }
}
