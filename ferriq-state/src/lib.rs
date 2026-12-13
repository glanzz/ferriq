//! Quantum state representations with SIMD kernels
//!
//! This crate has dense (`StateVector`) and sparse (`SparseState`) quantum
//! states, SIMD matrix-vector multiplication, and conversion between sparse
//! and dense.
//!
//! # State representations
//!
//! - Dense: the full 2^n amplitude vector, aligned for SIMD. Use it for
//!   highly entangled states.
//! - Sparse: a hash map that stores only the nonzero amplitudes.
//!
//! # Conversion
//!
//! A sparse state recommends conversion to dense once its density passes a
//! configurable threshold (10% by default).
//!
//! # Example
//!
//! ```
//! use ferriq_state::{SparseState, StateVector};
//! use num_complex::Complex64;
//!
//! // Start with sparse representation
//! let sparse = SparseState::new(10).unwrap();
//! println!("Initial density: {:.2}%", sparse.density() * 100.0);
//!
//! // Can convert to dense when needed
//! let dense_amplitudes = sparse.to_dense();
//! ```

pub mod adaptive_state;
pub mod cow_state;
pub mod dense_state;
pub mod density_matrix;
pub mod density_matrix_simulator;
pub mod error;
pub mod measurement;
pub mod monte_carlo_simulator;
pub mod observable;
pub mod simd;
pub mod single_precision_state;
pub mod sparse_state;
pub mod state_vector;
pub mod validation;

pub use adaptive_state::{AdaptiveState, StateStats};
pub use cow_state::{CowState, CowStats, MemoryStats};
pub use dense_state::DenseState;
pub use density_matrix::DensityMatrix;
pub use density_matrix_simulator::{DensityMatrixConfig, DensityMatrixSimulator, SimulationStats};
pub use error::{Result, StateError};
pub use measurement::{
    ComputationalBasis, Measurement, MeasurementResult, MidCircuitMeasurement, SamplingResult,
};
pub use monte_carlo_simulator::{MonteCarloConfig, MonteCarloSimulator, MonteCarloStats};
pub use observable::{Pauli, PauliObservable, PauliString};
pub use single_precision_state::{SinglePrecisionError, SinglePrecisionState};
pub use sparse_state::{AHashMap as SparseAmplitudeMap, SparseState};
pub use state_vector::StateVector;
