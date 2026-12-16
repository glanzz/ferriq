use super::result::PySimulationResult;
use crate::core::circuit::PyCircuit;
use crate::noise::hardware::PyHardwareNoiseModel;
use ferriq_core::noise::types::NoiseChannel;
use ferriq_state::AdaptiveState;
use pyo3::prelude::*;
use rand::Rng;
use std::collections::HashMap;

/// Configuration for a :class:`Simulator`.
///
/// Bundles the knobs that control how a simulation is run: the number of
/// measurement shots to sample, an optional random seed, and an optional
/// :class:`HardwareNoiseModel` describing device imperfections to apply
/// during execution. Pass a configured instance to :class:`Simulator` to
/// control its behavior.
#[pyclass(from_py_object, name = "SimulatorConfig")]
#[derive(Clone)]
pub struct PySimulatorConfig {
    pub shots: usize,
    pub seed: Option<u64>,
    pub noise_model: Option<PyHardwareNoiseModel>,
}

#[pymethods]
impl PySimulatorConfig {
    /// Create a new simulator configuration.
    ///
    /// Args:
    ///     shots: Number of measurement shots to sample when running with
    ///         :meth:`Simulator.run_with_shots`.
    ///     seed: Optional random seed. Currently unused by the simulator's
    ///         internal RNG, reserved for future reproducibility support.
    ///     noise_model: Optional :class:`HardwareNoiseModel` to apply during
    ///         simulation. When ``None``, circuits run noiselessly.
    #[new]
    #[pyo3(signature = (shots=1024, seed=None, noise_model=None))]
    #[pyo3(text_signature = "(shots=1024, seed=None, noise_model=None)")]
    fn new(shots: usize, seed: Option<u64>, noise_model: Option<PyHardwareNoiseModel>) -> Self {
        Self {
            shots,
            seed,
            noise_model,
        }
    }

    /// The configured number of measurement shots.
    #[getter]
    fn shots(&self) -> usize {
        self.shots
    }

    /// Set the number of measurement shots.
    #[setter]
    fn set_shots(&mut self, shots: usize) {
        self.shots = shots;
    }
}

/// Quantum circuit simulator.
///
/// Executes a :class:`Circuit` against a state-vector backend, with optional
/// hardware noise. Noiseless circuits run through an optimizing engine with
/// gate fusion and parallel kernels for speed; when a
/// :class:`HardwareNoiseModel` is configured, each shot is simulated
/// individually with stochastic noise and readout errors applied. Configure
/// behavior at construction time with a :class:`SimulatorConfig`.
#[pyclass(name = "Simulator")]
pub struct PySimulator {
    config: PySimulatorConfig,
    /// Runs noiseless circuits with gate fusion and the parallel kernels.
    /// Kept between calls so its fusion cache helps parameter sweeps.
    engine: ferriq_sim::Simulator,
}

#[pymethods]
impl PySimulator {
    /// Create a new simulator.
    ///
    /// Args:
    ///     config: Optional :class:`SimulatorConfig` controlling shots, seed,
    ///         and noise model. Defaults to 1024 shots with no noise model.
    #[new]
    #[pyo3(signature = (config=None))]
    #[pyo3(text_signature = "(config=None)")]
    fn new(config: Option<PySimulatorConfig>) -> Self {
        let config = config.unwrap_or_else(|| PySimulatorConfig::new(1024, None, None));
        let engine = ferriq_sim::Simulator::new(ferriq_sim::SimulatorConfig::default());
        Self { config, engine }
    }

    /// Run `circuit` once and return its final state.
    ///
    /// When no noise model is configured, the circuit is executed on the
    /// optimizing noiseless engine (released from the GIL) since the result
    /// does not depend on random draws. When a noise model is configured,
    /// a single noisy shot is simulated instead.
    ///
    /// Args:
    ///     circuit: The :class:`Circuit` to execute.
    ///
    /// Returns:
    ///     SimulationResult: The resulting state vector and associated data.
    fn run(&self, py: Python<'_>, circuit: &PyCircuit) -> PyResult<PySimulationResult> {
        // Without noise the final state does not depend on random draws, so
        // the optimizing simulator can run it, with the GIL released.
        if self.config.noise_model.is_none() && !circuit.inner.is_empty() {
            let engine = &self.engine;
            let inner = &circuit.inner;
            let result = py
                .detach(|| engine.run(inner))
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
            return Ok(PySimulationResult {
                state: result.state,
            });
        }
        self.run_single_shot(circuit)
    }

    /// Run `circuit` repeatedly and tally measurement outcomes.
    ///
    /// Each shot is simulated independently (including any configured
    /// noise), then all qubits are measured and the resulting bitstring
    /// (most significant qubit first) is tallied.
    ///
    /// Args:
    ///     circuit: The :class:`Circuit` to execute.
    ///     shots: Number of times to run and measure the circuit.
    ///
    /// Returns:
    ///     dict[str, int]: Mapping from measured bitstring to how many of
    ///     the shots produced it.
    fn run_with_shots(
        &self,
        circuit: &PyCircuit,
        shots: usize,
    ) -> PyResult<HashMap<String, usize>> {
        let mut counts = HashMap::new();

        for _ in 0..shots {
            let mut result = self.run_single_shot(circuit)?;
            let outcome = self.measure_all_qubits(&mut result.state)?;
            *counts.entry(outcome).or_insert(0) += 1;
        }

        Ok(counts)
    }
}

impl PySimulator {
    /// Simulate one shot of `circuit`, applying noise after each gate if a
    /// noise model is configured. Not exposed to Python.
    fn run_single_shot(&self, circuit: &PyCircuit) -> PyResult<PySimulationResult> {
        let num_qubits = circuit.inner.num_qubits();
        let mut state = AdaptiveState::new(num_qubits)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        for gate_op in circuit.inner.operations() {
            let gate = gate_op.gate();
            let qubits = gate_op.qubits();

            // Apply gate
            if let Some(matrix_flat) = gate.matrix() {
                let n = qubits.len();

                if n == 1 {
                    let matrix = [
                        [matrix_flat[0], matrix_flat[1]],
                        [matrix_flat[2], matrix_flat[3]],
                    ];
                    state
                        .apply_single_qubit_gate(&matrix, qubits[0].into())
                        .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
                } else if n == 2 {
                    let matrix = [
                        [
                            matrix_flat[0],
                            matrix_flat[1],
                            matrix_flat[2],
                            matrix_flat[3],
                        ],
                        [
                            matrix_flat[4],
                            matrix_flat[5],
                            matrix_flat[6],
                            matrix_flat[7],
                        ],
                        [
                            matrix_flat[8],
                            matrix_flat[9],
                            matrix_flat[10],
                            matrix_flat[11],
                        ],
                        [
                            matrix_flat[12],
                            matrix_flat[13],
                            matrix_flat[14],
                            matrix_flat[15],
                        ],
                    ];
                    state
                        .apply_two_qubit_gate(&matrix, qubits[0].into(), qubits[1].into())
                        .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
                } else {
                    return Err(pyo3::exceptions::PyNotImplementedError::new_err(format!(
                        "{}-qubit gates not yet supported",
                        n
                    )));
                }
            }

            // Apply noise if enabled
            if let Some(noise_model) = &self.config.noise_model {
                self.apply_noise(&mut state, noise_model, qubits)?;
            }
        }

        Ok(PySimulationResult { state })
    }

    /// Stochastically apply amplitude damping, phase damping, and
    /// depolarizing noise for a gate acting on `qubits`, sampled from
    /// `noise_model`. Not exposed to Python.
    fn apply_noise(
        &self,
        state: &mut AdaptiveState,
        noise_model: &PyHardwareNoiseModel,
        qubits: &[ferriq_core::QubitId],
    ) -> PyResult<()> {
        let n = qubits.len();
        let gate_noise = if n == 1 {
            noise_model
                .inner
                .single_qubit_gate_noise(qubits[0].into())
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?
        } else if n == 2 {
            noise_model
                .inner
                .two_qubit_gate_noise(qubits[0].into(), qubits[1].into())
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?
        } else {
            return Ok(());
        };

        let mut rng = rand::thread_rng();

        // Apply amplitude damping
        for (i, channel) in gate_noise.amplitude_damping.iter().enumerate() {
            let qubit: usize = gate_noise.qubits[i];
            let gamma = channel.gamma();

            let (_p0, p1) = state
                .measure_probability(qubit)
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

            let p_jump = gamma * p1;
            let kraus_ops = channel.kraus_operators();
            let op_idx = if rng.gen::<f64>() < p_jump { 1 } else { 0 };
            let op = &kraus_ops[op_idx];

            self.apply_kraus_op(state, qubit, op)?;
        }

        // Apply phase damping
        for (i, channel) in gate_noise.phase_damping.iter().enumerate() {
            let qubit: usize = gate_noise.qubits[i];
            let lambda = channel.lambda();
            let kraus_ops = channel.kraus_operators();
            let op_idx = if rng.gen::<f64>() < lambda { 1 } else { 0 };
            let op = &kraus_ops[op_idx];
            self.apply_kraus_op(state, qubit, op)?;
        }

        // Apply depolarizing
        for (i, channel) in gate_noise.depolarizing.iter().enumerate() {
            let qubit_idx = if gate_noise.depolarizing.len() == gate_noise.qubits.len() {
                i
            } else {
                gate_noise.qubits.len() - 1
            };

            let qubit = gate_noise.qubits[qubit_idx];
            let p = channel.error_probability();
            let r = rng.gen::<f64>();
            let op_idx = if r < 1.0 - p {
                0
            } else if r < 1.0 - p + p / 3.0 {
                1
            } else if r < 1.0 - p + 2.0 * p / 3.0 {
                2
            } else {
                3
            };

            let kraus_ops = channel.kraus_operators();
            let op = &kraus_ops[op_idx];
            self.apply_kraus_op(state, qubit, op)?;
        }

        Ok(())
    }

    /// Apply a single Kraus operator to `qubit` and renormalize the state.
    /// Not exposed to Python.
    fn apply_kraus_op(
        &self,
        state: &mut AdaptiveState,
        qubit: usize,
        op: &ferriq_core::noise::types::KrausOperator,
    ) -> PyResult<()> {
        let data = &op.matrix;
        let matrix = [[data[0], data[1]], [data[2], data[3]]];

        state
            .apply_single_qubit_gate(&matrix, qubit)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        state
            .normalize()
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(())
    }

    /// Measure every qubit in `state`, applying readout error if a noise
    /// model is configured, and return the outcome as a bitstring (most
    /// significant qubit first). Not exposed to Python.
    fn measure_all_qubits(&self, state: &mut AdaptiveState) -> PyResult<String> {
        let num_qubits = state.num_qubits();
        let mut outcome = String::with_capacity(num_qubits);
        let mut rng = rand::thread_rng();

        for i in 0..num_qubits {
            let mut bit = state
                .measure_qubit(i, rng.gen())
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

            // Apply readout error if noise model is present
            if let Some(noise_model) = &self.config.noise_model {
                if let Ok(readout) = noise_model.inner.readout_error(i) {
                    let p01 = readout.p01();
                    let p10 = readout.p10();

                    let r: f64 = rng.gen();
                    if bit == 0 {
                        if r < p01 {
                            bit = 1;
                        }
                    } else if r < p10 {
                        bit = 0;
                    }
                }
            }

            outcome.push(if bit == 1 { '1' } else { '0' });
        }

        // Reverse to match standard notation (q_n ... q_0)
        Ok(outcome.chars().rev().collect())
    }
}

pub fn register(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySimulatorConfig>()?;
    m.add_class::<PySimulator>()?;
    Ok(())
}
