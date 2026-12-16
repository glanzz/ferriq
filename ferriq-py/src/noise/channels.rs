use ferriq_core::noise::channels::{
    AmplitudeDamping as RustAmplitudeDamping, DepolarizingChannel as RustDepolarizing,
    PhaseDamping as RustPhaseDamping, ReadoutError as RustReadoutError,
};
use pyo3::prelude::*;

/// Depolarizing noise channel.
///
/// Models random Pauli errors applied after a gate: with probability
/// `1 - error_probability` nothing happens, and with probability
/// `error_probability / 3` each of an X, Y, or Z error is applied instead.
/// This is the most common symmetric single-qubit noise model and is a
/// reasonable stand-in for uniform random errors from all sources.
#[pyclass(name = "DepolarizingChannel")]
#[derive(Clone)]
pub struct PyDepolarizingChannel {
    pub inner: RustDepolarizing,
}

#[pymethods]
impl PyDepolarizingChannel {
    /// Create a depolarizing channel with the given error probability.
    ///
    /// Args:
    ///     error_probability: Probability ``p`` of a Pauli error, in ``[0, 1]``.
    ///
    /// Raises:
    ///     ValueError: If ``error_probability`` is not in ``[0, 1]``.
    #[new]
    #[pyo3(text_signature = "(error_probability)")]
    fn new(error_probability: f64) -> PyResult<Self> {
        let inner = RustDepolarizing::new(error_probability)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// The configured error probability ``p`` in ``[0, 1]``.
    #[getter]
    fn error_probability(&self) -> f64 {
        self.inner.error_probability()
    }

    /// A debug representation showing the configured error probability.
    fn __repr__(&self) -> String {
        format!("DepolarizingChannel(p={})", self.inner.error_probability())
    }
}

/// Amplitude damping channel.
///
/// Models energy relaxation (T1 decay): the excited state ``|1>`` decays to
/// the ground state ``|0>`` with probability ``gamma``, representing
/// spontaneous emission of energy to the environment. Construct directly
/// from a decay probability with :class:`AmplitudeDamping`, or derive it
/// from a T1 relaxation time and gate duration with
/// :meth:`AmplitudeDamping.from_t1`.
#[pyclass(name = "AmplitudeDamping")]
#[derive(Clone)]
pub struct PyAmplitudeDamping {
    pub inner: RustAmplitudeDamping,
}

#[pymethods]
impl PyAmplitudeDamping {
    /// Create an amplitude damping channel with the given decay probability.
    ///
    /// Args:
    ///     gamma: Decay probability ``γ`` in ``[0, 1]``.
    ///
    /// Raises:
    ///     ValueError: If ``gamma`` is not in ``[0, 1]``.
    #[new]
    #[pyo3(text_signature = "(gamma)")]
    fn new(gamma: f64) -> PyResult<Self> {
        let inner = RustAmplitudeDamping::new(gamma)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Create an amplitude damping channel from a T1 relaxation time and gate duration.
    ///
    /// Computes ``gamma = 1 - exp(-gate_time / t1)``.
    ///
    /// Args:
    ///     t1: T1 relaxation time (same units as ``gate_time``).
    ///     gate_time: Duration of the gate operation.
    ///
    /// Returns:
    ///     AmplitudeDamping: The derived channel.
    ///
    /// Raises:
    ///     ValueError: If ``t1`` is not positive or ``gate_time`` is negative.
    #[staticmethod]
    #[pyo3(text_signature = "(t1, gate_time)")]
    fn from_t1(t1: f64, gate_time: f64) -> PyResult<Self> {
        let inner = RustAmplitudeDamping::from_t1(t1, gate_time)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// The configured decay probability ``γ`` in ``[0, 1]``.
    #[getter]
    fn gamma(&self) -> f64 {
        self.inner.gamma()
    }

    /// A debug representation showing the configured decay probability.
    fn __repr__(&self) -> String {
        format!("AmplitudeDamping(gamma={})", self.inner.gamma())
    }
}

/// Phase damping channel.
///
/// Models pure dephasing (T2 decay): the qubit randomly acquires a phase
/// flip with probability ``lambda``, destroying quantum coherence without
/// any energy loss. Construct directly from a dephasing probability with
/// :class:`PhaseDamping`, or derive it from a T2 dephasing time and gate
/// duration with :meth:`PhaseDamping.from_t2`.
#[pyclass(name = "PhaseDamping")]
#[derive(Clone)]
pub struct PyPhaseDamping {
    pub inner: RustPhaseDamping,
}

#[pymethods]
impl PyPhaseDamping {
    /// Create a phase damping channel with the given dephasing probability.
    ///
    /// Args:
    ///     lambda: Dephasing probability ``λ`` in ``[0, 0.5]``.
    ///
    /// Raises:
    ///     ValueError: If ``lambda`` is not in ``[0, 0.5]``.
    #[new]
    #[pyo3(text_signature = "(lambda)")]
    fn new(lambda: f64) -> PyResult<Self> {
        let inner = RustPhaseDamping::new(lambda)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Create a phase damping channel from a T2 dephasing time and gate duration.
    ///
    /// Computes ``lambda = (1 - exp(-gate_time / t2)) / 2``.
    ///
    /// Args:
    ///     t2: T2 dephasing time (same units as ``gate_time``).
    ///     gate_time: Duration of the gate operation.
    ///
    /// Returns:
    ///     PhaseDamping: The derived channel.
    ///
    /// Raises:
    ///     ValueError: If ``t2`` is not positive or ``gate_time`` is negative.
    #[staticmethod]
    #[pyo3(text_signature = "(t2, gate_time)")]
    fn from_t2(t2: f64, gate_time: f64) -> PyResult<Self> {
        let inner = RustPhaseDamping::from_t2(t2, gate_time)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// The configured dephasing probability ``λ`` in ``[0, 0.5]``.
    #[getter]
    #[pyo3(name = "lambda_value")]
    fn lambda(&self) -> f64 {
        self.inner.lambda()
    }

    /// A debug representation showing the configured dephasing probability.
    fn __repr__(&self) -> String {
        format!("PhaseDamping(lambda={})", self.inner.lambda())
    }
}

/// Readout (measurement) error channel.
///
/// Models classical bit-flip errors introduced by imperfect measurement
/// hardware: a qubit in ``|0>`` is reported as ``1`` with probability
/// ``p01``, and a qubit in ``|1>`` is reported as ``0`` with probability
/// ``p10``. This error is applied to measurement outcomes, not via unitary
/// evolution of the state.
#[pyclass(name = "ReadoutError")]
#[derive(Clone)]
pub struct PyReadoutError {
    pub inner: RustReadoutError,
}

#[pymethods]
impl PyReadoutError {
    /// Create a readout error channel with independent 0->1 and 1->0 error rates.
    ///
    /// Args:
    ///     p01: Probability of measuring ``1`` when the state is ``0``, in ``[0, 1]``.
    ///     p10: Probability of measuring ``0`` when the state is ``1``, in ``[0, 1]``.
    ///
    /// Raises:
    ///     ValueError: If ``p01`` or ``p10`` is not in ``[0, 1]``.
    #[new]
    #[pyo3(text_signature = "(p01, p10)")]
    fn new(p01: f64, p10: f64) -> PyResult<Self> {
        let inner = RustReadoutError::new(p01, p10)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Create a readout error channel with equal 0->1 and 1->0 error rates.
    ///
    /// Args:
    ///     error_rate: Symmetric error probability in ``[0, 1]``, used for both ``p01`` and ``p10``.
    ///
    /// Returns:
    ///     ReadoutError: The symmetric channel.
    ///
    /// Raises:
    ///     ValueError: If ``error_rate`` is not in ``[0, 1]``.
    #[staticmethod]
    #[pyo3(text_signature = "(error_rate)")]
    fn symmetric(error_rate: f64) -> PyResult<Self> {
        let inner = RustReadoutError::symmetric(error_rate)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Probability of measuring ``1`` when the state is ``0``.
    #[getter]
    fn p01(&self) -> f64 {
        self.inner.p01()
    }

    /// Probability of measuring ``0`` when the state is ``1``.
    #[getter]
    fn p10(&self) -> f64 {
        self.inner.p10()
    }

    /// Average of ``p01`` and ``p10``.
    #[getter]
    fn average_error(&self) -> f64 {
        self.inner.average_error()
    }

    /// A debug representation showing the configured error rates.
    fn __repr__(&self) -> String {
        format!("ReadoutError(p01={}, p10={})", self.inner.p01(), self.inner.p10())
    }
}

pub fn register(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyDepolarizingChannel>()?;
    m.add_class::<PyAmplitudeDamping>()?;
    m.add_class::<PyPhaseDamping>()?;
    m.add_class::<PyReadoutError>()?;
    Ok(())
}
