use super::result::PySimulationResult;
use crate::core::circuit::PyCircuit;
use crate::noise::hardware::PyHardwareNoiseModel;
use ferriq_core::noise::types::NoiseChannel;
use ferriq_state::AdaptiveState;
use pyo3::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;
use std::sync::Mutex;

#[pyclass(from_py_object, name = "SimulatorConfig")]
#[derive(Clone)]
pub struct PySimulatorConfig {
    pub shots: usize,
    pub seed: Option<u64>,
    pub noise_model: Option<PyHardwareNoiseModel>,
}

#[pymethods]
impl PySimulatorConfig {
    #[new]
    #[pyo3(signature = (shots=1024, seed=None, noise_model=None))]
    fn new(shots: usize, seed: Option<u64>, noise_model: Option<PyHardwareNoiseModel>) -> Self {
        Self {
            shots,
            seed,
            noise_model,
        }
    }

    #[getter]
    fn shots(&self) -> usize {
        self.shots
    }

    #[setter]
    fn set_shots(&mut self, shots: usize) {
        self.shots = shots;
    }
}

#[pyclass(name = "Simulator")]
pub struct PySimulator {
    config: PySimulatorConfig,
    /// Runs noiseless circuits with gate fusion and the parallel kernels.
    /// Kept between calls so its fusion cache helps parameter sweeps.
    engine: ferriq_sim::Simulator,
    /// Draws for measurement, readout and noise. Seeded from
    /// `SimulatorConfig.seed` when one is given, so runs repeat exactly.
    rng: Mutex<StdRng>,
}

#[pymethods]
impl PySimulator {
    #[new]
    #[pyo3(signature = (config=None))]
    fn new(config: Option<PySimulatorConfig>) -> Self {
        let config = config.unwrap_or_else(|| PySimulatorConfig::new(1024, None, None));
        let engine = ferriq_sim::Simulator::new(ferriq_sim::SimulatorConfig::default());
        let rng = match config.seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_entropy(),
        };
        Self {
            config,
            engine,
            rng: Mutex::new(rng),
        }
    }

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
        let mut rng = self.lock_rng();
        self.run_single_shot(circuit, &mut rng)
    }

    fn run_with_shots(
        &self,
        py: Python<'_>,
        circuit: &PyCircuit,
        shots: usize,
    ) -> PyResult<HashMap<String, usize>> {
        // Without noise every shot sees the same final state, so simulate
        // once and draw all the shots from its probabilities.
        if self.config.noise_model.is_none() && !circuit.inner.is_empty() {
            let engine = &self.engine;
            let inner = &circuit.inner;
            let result = py
                .detach(|| engine.run(inner))
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
            // Lock only after the GIL is back, so a second Python thread
            // waiting on the lock cannot block this one from returning.
            let mut rng = self.lock_rng();
            return Ok(sample_counts(&result.state, circuit.inner.num_qubits(), shots, &mut rng));
        }

        let mut rng = self.lock_rng();
        let mut counts = HashMap::new();
        for _ in 0..shots {
            let mut result = self.run_single_shot(circuit, &mut rng)?;
            let outcome = self.measure_all_qubits(&mut result.state, &mut rng)?;
            *counts.entry(outcome).or_insert(0) += 1;
        }

        Ok(counts)
    }
}

/// Draws `shots` basis states from the probabilities of `state` and
/// counts them, keyed as bit strings with qubit 0 on the right.
///
/// The draws are the same as indexing a cumulative probability array with
/// `rng.gen::<f64>() * total` for each shot, so a seed gives the same counts
/// as before. Instead of building that array (8 bytes per basis state, on
/// top of a dense copy of the state), the draws are sorted and matched to
/// basis states in one sweep over the amplitudes. Extra memory is one `f64`
/// per shot, plus one entry per stored amplitude for a sparse state.
fn sample_counts(
    state: &AdaptiveState,
    num_qubits: usize,
    shots: usize,
    rng: &mut StdRng,
) -> HashMap<String, usize> {
    let dimension = 1usize << num_qubits;
    match state {
        AdaptiveState::Dense(dense) => {
            let probs = dense
                .amplitudes()
                .iter()
                .enumerate()
                .map(|(i, a)| (i, a.norm_sqr()));
            sample_counts_from(probs, dimension, num_qubits, shots, rng)
        },
        AdaptiveState::Sparse { state: sparse, .. } => {
            // Basis states with no stored amplitude add exactly 0.0 to the
            // running total, so skipping them gives the same sums.
            let mut entries: Vec<(usize, f64)> = sparse
                .amplitudes()
                .iter()
                .map(|(&i, a)| (i as usize, a.norm_sqr()))
                .collect();
            entries.sort_unstable_by_key(|&(i, _)| i);
            sample_counts_from(entries.into_iter(), dimension, num_qubits, shots, rng)
        },
    }
}

/// `probs` yields `(basis index, probability)` in increasing index order;
/// indices it skips have probability zero.
fn sample_counts_from<I>(
    probs: I,
    dimension: usize,
    num_qubits: usize,
    shots: usize,
    rng: &mut StdRng,
) -> HashMap<String, usize>
where
    I: Iterator<Item = (usize, f64)> + Clone,
{
    let total: f64 = probs.clone().fold(0.0, |sum, (_, p)| sum + p);

    let mut draws: Vec<f64> = (0..shots).map(|_| rng.gen::<f64>() * total).collect();
    draws.sort_unstable_by(f64::total_cmp);

    // For each draw r, the outcome is the first basis state whose running
    // total exceeds r, or the last basis state if none does.
    let mut by_index: HashMap<usize, usize> = HashMap::new();
    let mut probs = probs;
    let mut running = 0.0;
    let mut current: Option<usize> = None;
    for r in draws {
        while current.is_none() || running <= r {
            match probs.next() {
                Some((index, p)) => {
                    running += p;
                    current = Some(index);
                },
                None => {
                    current = Some(dimension - 1);
                    running = f64::INFINITY;
                },
            }
        }
        *by_index
            .entry(current.unwrap_or(dimension - 1))
            .or_insert(0) += 1;
    }

    by_index
        .into_iter()
        .map(|(index, count)| (format!("{:0width$b}", index, width = num_qubits), count))
        .collect()
}

impl PySimulator {
    fn lock_rng(&self) -> std::sync::MutexGuard<'_, StdRng> {
        // A panic while the lock was held leaves the generator usable.
        self.rng.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn run_single_shot(
        &self,
        circuit: &PyCircuit,
        rng: &mut StdRng,
    ) -> PyResult<PySimulationResult> {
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
                self.apply_noise(&mut state, noise_model, qubits, rng)?;
            }
        }

        Ok(PySimulationResult { state })
    }

    fn apply_noise(
        &self,
        state: &mut AdaptiveState,
        noise_model: &PyHardwareNoiseModel,
        qubits: &[ferriq_core::QubitId],
        rng: &mut StdRng,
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

    fn measure_all_qubits(&self, state: &mut AdaptiveState, rng: &mut StdRng) -> PyResult<String> {
        let num_qubits = state.num_qubits();
        let mut outcome = String::with_capacity(num_qubits);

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
