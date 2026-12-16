use crate::noise::channels::{
    PyAmplitudeDamping, PyDepolarizingChannel, PyPhaseDamping, PyReadoutError,
};
use ferriq_core::noise::hardware::HardwareNoiseModel as RustHardwareNoiseModel;
use pyo3::prelude::*;

/// Hardware-calibrated noise model.
///
/// Represents realistic device noise built from per-qubit T1/T2 relaxation
/// times, readout errors, and gate fidelities, plus optional time-aware
/// idle noise and crosstalk between qubits. Create an empty model with
/// :class:`HardwareNoiseModel` and configure it qubit-by-qubit, or start
/// from one of the built-in device presets (:meth:`ibm_washington`,
/// :meth:`google_sycamore`, :meth:`ionq_aria`, :meth:`ibm_falcon_5q`).
#[pyclass(from_py_object, name = "HardwareNoiseModel")]
#[derive(Clone)]
pub struct PyHardwareNoiseModel {
    pub inner: RustHardwareNoiseModel,
}

#[pymethods]
impl PyHardwareNoiseModel {
    /// Create a new hardware noise model with default (zero) noise.
    ///
    /// Args:
    ///     num_qubits: Number of qubits in the device.
    #[new]
    #[pyo3(text_signature = "(num_qubits)")]
    fn new(num_qubits: usize) -> Self {
        Self {
            inner: RustHardwareNoiseModel::new(num_qubits),
        }
    }

    /// Build a 127-qubit model with typical IBM Quantum Washington parameters.
    ///
    /// Based on publicly available calibration data (~100us T1, ~80us T2,
    /// ~1.5-2% readout error).
    ///
    /// Returns:
    ///     HardwareNoiseModel: The preset model.
    #[staticmethod]
    #[pyo3(text_signature = "()")]
    fn ibm_washington() -> Self {
        Self {
            inner: RustHardwareNoiseModel::ibm_washington(),
        }
    }

    /// Build a 53-qubit model with typical Google Sycamore parameters.
    ///
    /// Based on publicly available calibration data (~20us T1, ~15us T2,
    /// ~3% readout error).
    ///
    /// Returns:
    ///     HardwareNoiseModel: The preset model.
    #[staticmethod]
    #[pyo3(text_signature = "()")]
    fn google_sycamore() -> Self {
        Self {
            inner: RustHardwareNoiseModel::google_sycamore(),
        }
    }

    /// Build a 25-qubit model with typical IonQ Aria (trapped-ion) parameters.
    ///
    /// Trapped ions have excellent coherence but slower gates (~100ms T1,
    /// ~50ms T2, ~0.1% readout error).
    ///
    /// Returns:
    ///     HardwareNoiseModel: The preset model.
    #[staticmethod]
    #[pyo3(text_signature = "()")]
    fn ionq_aria() -> Self {
        Self {
            inner: RustHardwareNoiseModel::ionq_aria(),
        }
    }

    /// Build a 5-qubit model with typical IBM Falcon parameters and linear connectivity.
    ///
    /// Qubits are connected in a line (0-1-2-3-4) with two-qubit gates
    /// configured between each neighboring pair.
    ///
    /// Returns:
    ///     HardwareNoiseModel: The preset model.
    #[staticmethod]
    #[pyo3(text_signature = "()")]
    fn ibm_falcon_5q() -> Self {
        Self {
            inner: RustHardwareNoiseModel::ibm_falcon_5q(),
        }
    }

    /// Number of qubits in this model.
    fn num_qubits(&self) -> usize {
        self.inner.num_qubits()
    }

    /// Set the T1 relaxation time for a qubit.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///     t1: T1 relaxation time in microseconds.
    fn set_qubit_t1(&mut self, qubit: usize, t1: f64) {
        self.inner.set_qubit_t1(qubit, t1);
    }

    /// Set the T2 dephasing time for a qubit.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///     t2: T2 dephasing time in microseconds.
    fn set_qubit_t2(&mut self, qubit: usize, t2: f64) {
        self.inner.set_qubit_t2(qubit, t2);
    }

    /// Set the readout error rates for a qubit.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///     p01: Probability of measuring ``1`` when the state is ``0``.
    ///     p10: Probability of measuring ``0`` when the state is ``1``.
    fn set_readout_error(&mut self, qubit: usize, p01: f64, p10: f64) {
        self.inner.set_readout_error(qubit, p01, p10);
    }

    /// Set the single-qubit gate fidelity for a qubit.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///     fidelity: Gate fidelity in ``[0, 1]``.
    fn set_single_qubit_fidelity(&mut self, qubit: usize, fidelity: f64) {
        self.inner.set_single_qubit_fidelity(qubit, fidelity);
    }

    /// Set the two-qubit gate fidelity and duration for a qubit pair.
    ///
    /// Args:
    ///     qubit1: First qubit index.
    ///     qubit2: Second qubit index.
    ///     fidelity: Gate fidelity in ``[0, 1]``.
    ///     duration_us: Gate duration in microseconds.
    fn set_two_qubit_gate(
        &mut self,
        qubit1: usize,
        qubit2: usize,
        fidelity: f64,
        duration_us: f64,
    ) {
        self.inner
            .set_two_qubit_gate(qubit1, qubit2, fidelity, duration_us);
    }

    /// Enable or disable time-aware idle noise modeling.
    ///
    /// Args:
    ///     enabled: Whether idle qubits should accumulate T1/T2 decay over time.
    fn set_idle_noise_enabled(&mut self, enabled: bool) {
        self.inner.set_idle_noise_enabled(enabled);
    }

    /// Whether idle noise modeling is currently enabled.
    fn is_idle_noise_enabled(&self) -> bool {
        self.inner.is_idle_noise_enabled()
    }

    /// Enable or disable crosstalk effects between qubits.
    ///
    /// Args:
    ///     enabled: Whether crosstalk between neighboring qubits is modeled.
    fn set_crosstalk_enabled(&mut self, enabled: bool) {
        self.inner.set_crosstalk_enabled(enabled);
    }

    /// Whether crosstalk modeling is currently enabled.
    fn is_crosstalk_enabled(&self) -> bool {
        self.inner.is_crosstalk_enabled()
    }

    // Helper methods to get noise channels for a qubit (useful for debugging/inspection)

    /// Get the amplitude damping channel for a qubit after a single-qubit gate.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///
    /// Returns:
    ///     AmplitudeDamping: The channel derived from this qubit's T1 and gate time.
    ///
    /// Raises:
    ///     ValueError: If ``qubit`` is out of range.
    fn amplitude_damping_single_gate(&self, qubit: usize) -> PyResult<PyAmplitudeDamping> {
        let inner = self
            .inner
            .amplitude_damping_single_gate(qubit)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(PyAmplitudeDamping { inner })
    }

    /// Get the phase damping channel for a qubit after a single-qubit gate.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///
    /// Returns:
    ///     PhaseDamping: The channel derived from this qubit's T2 and gate time.
    ///
    /// Raises:
    ///     ValueError: If ``qubit`` is out of range.
    fn phase_damping_single_gate(&self, qubit: usize) -> PyResult<PyPhaseDamping> {
        let inner = self
            .inner
            .phase_damping_single_gate(qubit)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(PyPhaseDamping { inner })
    }

    /// Get the depolarizing channel for a qubit's single-qubit gate.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///
    /// Returns:
    ///     DepolarizingChannel: The channel derived from this qubit's gate infidelity.
    ///
    /// Raises:
    ///     ValueError: If ``qubit`` is out of range.
    fn depolarizing_single_gate(&self, qubit: usize) -> PyResult<PyDepolarizingChannel> {
        let inner = self
            .inner
            .depolarizing_single_gate(qubit)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(PyDepolarizingChannel { inner })
    }

    /// Get the readout error channel for a qubit.
    ///
    /// Args:
    ///     qubit: Qubit index.
    ///
    /// Returns:
    ///     ReadoutError: The configured readout error for this qubit.
    ///
    /// Raises:
    ///     ValueError: If ``qubit`` is out of range.
    fn readout_error(&self, qubit: usize) -> PyResult<PyReadoutError> {
        let inner = self
            .inner
            .readout_error(qubit)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(PyReadoutError { inner })
    }
}

pub fn register(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyHardwareNoiseModel>()?;
    Ok(())
}
