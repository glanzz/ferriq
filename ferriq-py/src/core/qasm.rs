//! OpenQASM 2.0 import for Python
//!
//! Wraps `ferriq::qasm`, so Python code can simulate circuits written by
//! other tools, such as `qiskit.qasm2.dumps`, QASMBench or MQT Bench.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::sync::Arc;

use ferriq::qasm::{parse_qasm2, QasmProgram};

use super::circuit::PyCircuit;

pyo3::create_exception!(
    ferriq,
    QasmError,
    PyValueError,
    "An OpenQASM program could not be read. The message names the line and column."
);

/// A circuit read from an OpenQASM 2.0 program, with its registers and
/// measurements.
///
/// Qubits from several `qreg` declarations are numbered in declaration
/// order, starting at 0. `measure` statements don't become gates: they are
/// listed in `measurements` as `(qubit, clbit)` pairs.
///
/// # Examples
///
/// ```python
/// import ferriq
///
/// program = ferriq.parse_qasm('''
/// OPENQASM 2.0;
/// include "qelib1.inc";
/// qreg q[2];
/// creg c[2];
/// h q[0];
/// cx q[0], q[1];
/// measure q -> c;
/// ''')
/// print(program.circuit.num_qubits)   # 2
/// print(program.measurements)         # [(0, 0), (1, 1)]
/// ```
#[pyclass(name = "QasmProgram", module = "ferriq", frozen)]
pub struct PyQasmProgram {
    circuit: Arc<ferriq_core::Circuit>,
    qregs: Vec<(String, usize, usize)>,
    cregs: Vec<(String, usize, usize)>,
    num_clbits: usize,
    measurements: Vec<(usize, usize)>,
}

impl From<QasmProgram> for PyQasmProgram {
    fn from(program: QasmProgram) -> Self {
        let registers = |regs: &[ferriq::qasm::Register]| {
            regs.iter()
                .map(|r| (r.name.clone(), r.offset, r.size))
                .collect()
        };
        Self {
            qregs: registers(&program.qregs),
            cregs: registers(&program.cregs),
            num_clbits: program.num_clbits,
            measurements: program
                .measurements
                .iter()
                .map(|m| (m.qubit, m.clbit))
                .collect(),
            circuit: Arc::new(program.circuit),
        }
    }
}

#[pymethods]
impl PyQasmProgram {
    /// The gates of the program, ready to simulate.
    #[getter]
    fn circuit(&self) -> PyCircuit {
        PyCircuit {
            inner: Arc::clone(&self.circuit),
        }
    }

    /// Quantum registers as `(name, first_qubit, size)`, in declaration order.
    #[getter]
    fn qregs(&self) -> Vec<(String, usize, usize)> {
        self.qregs.clone()
    }

    /// Classical registers as `(name, first_bit, size)`, in declaration order.
    #[getter]
    fn cregs(&self) -> Vec<(String, usize, usize)> {
        self.cregs.clone()
    }

    /// Total number of classical bits.
    #[getter]
    fn num_clbits(&self) -> usize {
        self.num_clbits
    }

    /// Every `measure`, in program order, as `(qubit, clbit)` pairs.
    #[getter]
    fn measurements(&self) -> Vec<(usize, usize)> {
        self.measurements.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "QasmProgram(qubits={}, gates={}, clbits={}, measurements={})",
            self.circuit.num_qubits(),
            self.circuit.len(),
            self.num_clbits,
            self.measurements.len()
        )
    }
}

/// Read an OpenQASM 2.0 program.
///
/// Args:
///     source: The program text, starting with `OPENQASM 2.0;`.
///
/// Returns:
///     A `QasmProgram` with the circuit, registers and measurements.
///
/// Raises:
///     QasmError: The program has a syntax error or uses something Ferriq
///         doesn't support yet, such as `reset`, `if`, or OpenQASM 3. The
///         message names the line and column.
#[pyfunction]
pub fn parse_qasm(py: Python<'_>, source: &str) -> PyResult<PyQasmProgram> {
    let source = source.to_owned();
    py.detach(move || parse_qasm2(&source))
        .map(PyQasmProgram::from)
        .map_err(|e| QasmError::new_err(e.to_string()))
}

/// Read an OpenQASM 2.0 program and return only its circuit.
///
/// Measurements in the program are left out; use `parse_qasm` to get them.
pub(crate) fn circuit_from_qasm(py: Python<'_>, source: &str) -> PyResult<PyCircuit> {
    let program = parse_qasm(py, source)?;
    Ok(PyCircuit {
        inner: program.circuit,
    })
}

/// Register the QASM types and functions with the Python module
pub fn register(py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("QasmError", py.get_type::<QasmError>())?;
    m.add_class::<PyQasmProgram>()?;
    m.add_function(wrap_pyfunction!(parse_qasm, m)?)?;
    Ok(())
}
