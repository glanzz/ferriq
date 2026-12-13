//! Quantum circuit simulator for Ferriq
//!
//! This crate is Ferriq's simulation engine. It evolves the quantum state,
//! switches between sparse and dense storage as needed, and runs in parallel.
//!
//! # Features
//!
//! - The state switches between sparse and dense storage on its own.
//! - Gates on large states are applied on several threads.
//! - Circuits can be optimized before they run.
//! - Thresholds and execution parameters are configurable.
//! - Runs can report execution statistics and profiling data.
//!
//! # Example
//!
//! ```ignore
//! use ferriq_sim::{Simulator, SimulatorConfig};
//! use ferriq_core::Circuit;
//!
//! // Create simulator with custom config
//! let config = SimulatorConfig {
//!     sparse_threshold: 0.1,
//!     parallel_threshold: 10,
//!     shots: 1024,
//!     ..Default::default()
//! };
//!
//! let simulator = Simulator::new(config);
//!
//! // Simulate circuit
//! let mut circuit = Circuit::new(3);
//! // ... add gates ...
//!
//! let result = simulator.run(&circuit)?;
//! println!("Final state: {:?}", result.state);
//! ```

pub mod config;
pub mod error;
pub mod execution_engine;
pub mod gpu;
pub mod result;
pub mod simulator;
pub mod statistics;

pub mod batch_eval;
pub mod gradient;
pub mod mps;
pub mod pauli_propagation;
pub mod qaoa;
pub mod stabilizer;
pub mod vqe_qaoa_helpers;

mod autodiff;

pub use vqe_qaoa_helpers::{qaoa_circuit, vqe_hardware_efficient_ansatz};

pub use config::SimulatorConfig;
pub use error::{Result, SimulatorError};
pub use result::{MeasurementCounts, SimulationResult};
pub use simulator::Simulator;
pub use statistics::ExecutionStatistics;

pub use autodiff::{compute_gradients_ad, DifferentiableParameter};
pub use batch_eval::{run_batch, run_batch_expectation};
pub use mps::{
    is_1d_candidate as mps_is_1d_candidate, MpsConfig, MpsError, MpsExpectationResult, MpsState,
};
pub use pauli_propagation::{
    expectation_value as pauli_propagation_expectation_value, PauliPropagationError,
    PropagationConfig, PropagationResult, RecommendedBackend,
};
pub use stabilizer::{is_clifford_circuit, sample_bitstrings, StabilizerError, StabilizerTableau};
