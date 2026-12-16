//! Python bindings for circuit compilation and optimization

use crate::core::circuit::PyCircuit;
use ferriq_compiler::{create_compiler, CircuitAnalysis, Compiler, OptimizationLevel};
use pyo3::prelude::*;

/// Optimization level presets for a :class:`Compiler`.
///
/// Selects which optimization passes `Compiler` runs and how many
/// fixed-point iterations it is allowed: ``O0`` runs no passes at all
/// (useful as a debug baseline), ``O1`` runs dead-code elimination only,
/// ``O2`` (the default) adds template matching and gate fusion for a
/// balanced pipeline, and ``O3`` further adds gate commutation for the most
/// aggressive optimization at a higher compile-time cost.
#[pyclass(from_py_object, name = "OptimizationLevel")]
#[derive(Clone, Copy)]
pub enum PyOptimizationLevel {
    O0 = 0,
    O1 = 1,
    O2 = 2,
    O3 = 3,
}

impl From<PyOptimizationLevel> for OptimizationLevel {
    fn from(level: PyOptimizationLevel) -> Self {
        match level {
            PyOptimizationLevel::O0 => OptimizationLevel::O0,
            PyOptimizationLevel::O1 => OptimizationLevel::O1,
            PyOptimizationLevel::O2 => OptimizationLevel::O2,
            PyOptimizationLevel::O3 => OptimizationLevel::O3,
        }
    }
}

/// Circuit optimizer.
///
/// Applies a fixed pipeline of optimization passes (dead-code elimination,
/// gate commutation, template matching, gate fusion) to a :class:`Circuit`,
/// chosen by the requested :class:`OptimizationLevel`. Build one with a
/// level and reuse it to compile circuits with :meth:`compile`.
#[pyclass(name = "Compiler")]
pub struct PyCompiler {
    inner: Compiler,
}

#[pymethods]
impl PyCompiler {
    /// Create a compiler configured for the given optimization level.
    ///
    /// Args:
    ///     level: The :class:`OptimizationLevel` preset to use. Defaults to
    ///         ``OptimizationLevel.O2``.
    #[new]
    #[pyo3(signature = (level=PyOptimizationLevel::O2))]
    #[pyo3(text_signature = "(level)")]
    fn new(level: PyOptimizationLevel) -> Self {
        let compiler = create_compiler(level.into());
        Self { inner: compiler }
    }

    /// Optimize a copy of `circuit` and return the result.
    ///
    /// Runs the compiler's registered passes over a clone of `circuit`,
    /// repeating the full pass sequence until a round makes no further
    /// changes or the iteration budget for this optimization level is
    /// reached. The original `circuit` is left unmodified.
    ///
    /// Args:
    ///     circuit: The :class:`Circuit` to optimize.
    ///
    /// Returns:
    ///     Circuit: A new, optimized circuit.
    fn compile(&self, py: Python, circuit: &PyCircuit) -> PyResult<PyCircuit> {
        // Clone the circuit to avoid modifying the original
        let mut cloned_circuit = circuit.inner().clone();

        // Run compilation
        // We release GIL because compilation might be expensive
        py.detach(|| self.inner.compile(&mut cloned_circuit))
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        // Return new PyCircuit
        Ok(PyCircuit::from(cloned_circuit))
    }
}

/// Static analysis of a circuit's gate composition and resource needs.
///
/// Bundles gate-level statistics (gate count, depth, multi-qubit gate
/// count), resource estimates for simulating the circuit (time, memory),
/// and a parallelism measure, without actually running the circuit. Build
/// one with :meth:`analyze`.
#[pyclass(name = "CircuitAnalysis")]
pub struct PyCircuitAnalysis {
    inner: CircuitAnalysis,
}

#[pymethods]
impl PyCircuitAnalysis {
    /// Analyze `circuit` and return its statistics.
    ///
    /// Args:
    ///     circuit: The :class:`Circuit` to analyze.
    ///
    /// Returns:
    ///     CircuitAnalysis: The computed statistics.
    #[staticmethod]
    #[pyo3(text_signature = "(circuit)")]
    fn analyze(circuit: &PyCircuit) -> PyResult<Self> {
        let analysis = CircuitAnalysis::analyze(circuit.inner())
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
        Ok(Self { inner: analysis })
    }

    /// A human-readable summary of the analysis.
    fn __str__(&self) -> String {
        format!("{}", self.inner)
    }

    /// Total number of gates in the circuit.
    #[getter]
    fn gate_count(&self) -> usize {
        self.inner.statistics.total_gates
    }

    /// Circuit depth: the length of the longest chain of dependent gates.
    #[getter]
    fn depth(&self) -> usize {
        self.inner.statistics.depth
    }

    /// Number of gates acting on three or more qubits.
    #[getter]
    fn multi_qubit_gate_count(&self) -> usize {
        self.inner.statistics.multi_qubit_gates
    }

    /// Heuristic estimate of simulation execution time, in microseconds.
    #[getter]
    fn estimated_time_us(&self) -> f64 {
        self.inner.resources.estimated_time_us
    }

    /// Memory required to hold a dense state vector for this circuit's
    /// qubit count, in bytes.
    #[getter]
    fn dense_memory_bytes(&self) -> usize {
        self.inner.resources.dense_memory_bytes
    }

    /// Average number of gates that can execute concurrently per
    /// dependency layer (1.0 if parallelism data is unavailable).
    #[getter]
    fn parallelism_factor(&self) -> f64 {
        self.inner.parallelism_factor()
    }
}

pub fn register(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyOptimizationLevel>()?;
    m.add_class::<PyCompiler>()?;
    m.add_class::<PyCircuitAnalysis>()?;
    Ok(())
}
