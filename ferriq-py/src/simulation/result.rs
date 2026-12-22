use ferriq_state::AdaptiveState;
use num_complex::Complex64;
use numpy::PyArray1;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use rayon::prelude::*;

/// States with at least this many amplitudes sum each Pauli term in parallel.
const PARALLEL_AMPLITUDES: usize = 1 << 14;

/// <psi|P|psi> for the Pauli string with X or Y on the qubits in `x_mask` and
/// Z or Y on the qubits in `z_mask` (Y on qubits in both). Qubit q is bit q.
///
/// P|i> = i^(number of Y) * (-1)^popcount(i & z_mask) |i ^ x_mask>, so the
/// value is the sum over i of conj(psi[i ^ x_mask]) * psi[i] * that phase.
fn pauli_expectation(amplitudes: &[Complex64], x_mask: usize, z_mask: usize) -> Complex64 {
    let term = |i: usize| {
        let value = amplitudes[i ^ x_mask].conj() * amplitudes[i];
        if (i & z_mask).count_ones() & 1 == 1 {
            -value
        } else {
            value
        }
    };
    let sum: Complex64 = if amplitudes.len() >= PARALLEL_AMPLITUDES {
        (0..amplitudes.len())
            .into_par_iter()
            .with_min_len(4096)
            .map(term)
            .sum()
    } else {
        (0..amplitudes.len()).map(term).sum()
    };
    let y_phase = match (x_mask & z_mask).count_ones() % 4 {
        0 => Complex64::new(1.0, 0.0),
        1 => Complex64::new(0.0, 1.0),
        2 => Complex64::new(-1.0, 0.0),
        _ => Complex64::new(0.0, -1.0),
    };
    sum * y_phase
}

#[pyclass(name = "SimulationResult")]
pub struct PySimulationResult {
    pub state: AdaptiveState,
}

#[pymethods]
impl PySimulationResult {
    #[getter]
    fn state_vector<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<Complex64>> {
        let dense_vec = self.state.to_dense_vec();
        PyArray1::from_vec(py, dense_vec)
    }

    #[getter]
    fn probabilities<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray1<f64>>> {
        let probs: Vec<f64> = match &self.state {
            AdaptiveState::Dense(state) => {
                state.amplitudes().iter().map(|a| a.norm_sqr()).collect()
            },
            AdaptiveState::Sparse { state, .. } => {
                // One pass over the stored amplitudes instead of a hash
                // lookup for every basis state.
                let mut probs = vec![0.0; state.dimension()];
                for (&i, a) in state.amplitudes() {
                    probs[i as usize] = a.norm_sqr();
                }
                probs
            },
        };

        Ok(PyArray1::from_vec(py, probs))
    }

    /// Expectation values of Pauli strings on the final state.
    ///
    /// Each string is given by two bit masks: `x_masks[k]` has bit q set
    /// where term k has X or Y on qubit q, and `z_masks[k]` where it has Z or
    /// Y. Returns one complex value per term, without any coefficient.
    fn pauli_expectations<'py>(
        &self,
        py: Python<'py>,
        x_masks: Vec<u64>,
        z_masks: Vec<u64>,
    ) -> PyResult<Bound<'py, PyArray1<Complex64>>> {
        if x_masks.len() != z_masks.len() {
            return Err(PyValueError::new_err("x_masks and z_masks must have the same length"));
        }
        let num_qubits = self.state.num_qubits();
        let limit = if num_qubits >= 64 {
            u64::MAX
        } else {
            (1u64 << num_qubits) - 1
        };
        if x_masks
            .iter()
            .chain(&z_masks)
            .any(|&mask| mask & !limit != 0)
        {
            return Err(PyValueError::new_err(format!(
                "a Pauli mask names a qubit outside this {num_qubits}-qubit state"
            )));
        }

        let owned;
        let amplitudes: &[Complex64] = match &self.state {
            AdaptiveState::Dense(state) => state.amplitudes(),
            AdaptiveState::Sparse { .. } => {
                owned = self.state.to_dense_vec();
                &owned
            },
        };
        let values: Vec<Complex64> = py.detach(|| {
            x_masks
                .iter()
                .zip(&z_masks)
                .map(|(&x, &z)| pauli_expectation(amplitudes, x as usize, z as usize))
                .collect()
        });
        Ok(PyArray1::from_vec(py, values))
    }
}

pub fn register(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySimulationResult>()?;
    Ok(())
}
