//! Optimized gate application kernels
//!
//! This module provides highly optimized implementations for applying
//! various types of quantum gates to state vectors.

pub mod controlled;
pub mod diagonal;
pub mod matrix;
pub mod single_qubit;
pub mod sparse;
mod structured;
pub mod three_qubit;
pub mod two_qubit;

use crate::execution_engine::error::{ExecutionError, Result};

/// The number of qubits a dense state of `n` amplitudes holds.
///
/// Errors unless `n` is a power of two: several kernels index the state with
/// raw pointers on the assumption that it is.
pub(crate) fn state_num_qubits(n: usize) -> Result<usize> {
    if !n.is_power_of_two() {
        return Err(ExecutionError::ValidationFailed {
            reason: format!("state has {n} amplitudes, which is not a power of two"),
        });
    }
    Ok(n.trailing_zeros() as usize)
}

pub use controlled::{apply_controlled_gate, apply_multi_controlled};
pub use diagonal::{apply_diagonal_gate, apply_phase_gate};
pub use matrix::GateMatrix;
pub use single_qubit::apply_single_qubit_dense;
pub use sparse::{apply_single_qubit_sparse, apply_three_qubit_sparse, apply_two_qubit_sparse};
pub use three_qubit::apply_three_qubit_dense;
pub use two_qubit::{apply_cnot, apply_cz, apply_swap, apply_two_qubit_dense};

use num_complex::Complex64;

/// Standard gate matrix type
pub type Matrix2x2 = [[Complex64; 2]; 2];
pub type Matrix4x4 = [[Complex64; 4]; 4];
pub type Matrix8x8 = [[Complex64; 8]; 8];

#[cfg(test)]
mod tests {
    use super::*;
    use num_complex::Complex64;

    // A state whose length is not a power of two used to reach raw-pointer
    // writes past its end in the parallel three-qubit and controlled kernels.
    #[test]
    fn kernels_reject_states_that_are_not_a_power_of_two() {
        let one = Complex64::new(1.0, 0.0);
        let mut state = vec![one; 24];
        let m2 = [[one; 2]; 2];
        let m4 = [[one; 4]; 4];
        let m8 = [[one; 8]; 8];
        assert!(apply_single_qubit_dense(&m2, 0, &mut state, true, 0).is_err());
        assert!(apply_two_qubit_dense(&m4, 0, 1, &mut state, true, 0).is_err());
        assert!(apply_cnot(0, 1, &mut state, true, 0).is_err());
        assert!(apply_cz(0, 1, &mut state, true, 0).is_err());
        assert!(apply_swap(0, 1, &mut state, true, 0).is_err());
        assert!(apply_three_qubit_dense(&m8, 1, 2, 3, &mut state, true, 0).is_err());
        assert!(apply_controlled_gate(0, 1, &m2, &mut state, true, 0).is_err());
        assert!(apply_multi_controlled(&[0, 1], 2, &m2, &mut state, true, 0).is_err());
        assert_eq!(state_num_qubits(16).unwrap(), 4);
        assert!(state_num_qubits(0).is_err());
    }
}
