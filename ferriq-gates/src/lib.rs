//! Quantum gate library for Ferriq
//!
//! This crate has the standard quantum gates. The matrices of the common gates
//! are computed at compile time with const evaluation.
//!
//! # Features
//!
//! - Common gates (H, X, Y, Z, CNOT, ...) have their matrices computed at
//!   compile time, so they cost nothing at run time.
//! - Rotation matrices for common angles are computed ahead of time and
//!   embedded in the binary.
//! - All gates implement the `Gate` trait from `ferriq-core`.
//! - Rotation gates (RX, RY, RZ) and phase gates take parameters.
//! - The library covers the commonly used quantum gates.
//! - Lookup tables speed up small-angle rotations.
//! - Faster versions of the rotation gates can replace the standard ones
//!   without other code changes.
//! - A universal cache tries each cache level in turn and falls back to
//!   computing the matrix.
//!
//! # Examples
//!
//! ## Basic gate usage
//!
//! ```
//! use ferriq_gates::standard::{Hadamard, CNot, RotationX};
//! use ferriq_gates::matrices;
//! use std::f64::consts::PI;
//!
//! // Access pre-computed gate matrices
//! let h_matrix = Hadamard::matrix();
//! let cnot_matrix = CNot::matrix();
//!
//! // Create parameterized gates
//! let rx_gate = RotationX::new(PI / 2.0);
//! let rx_matrix = rx_gate.matrix();
//!
//! // Direct access to raw matrices
//! let pauli_x = &matrices::PAULI_X;
//! let swap = &matrices::SWAP;
//! ```
//!
//! ## Small-angle rotations
//!
//! For circuits with many small-angle rotations, which are common in VQE and
//! QAOA, the lookup tables are faster:
//!
//! ```
//! use ferriq_gates::optimized::{create_global_lookup_table, OptimizedRotationX};
//!
//! // Create a shared lookup table (do once at program start)
//! let table = create_global_lookup_table();
//!
//! // Use optimized rotation gates
//! let rx = OptimizedRotationX::new(0.01, &table);
//! let matrix = rx.compute_matrix(); // Fast lookup
//! ```
//!
//! See the `lookup` and `optimized` modules for more details.

pub mod compile_time_cache;
pub mod custom;
pub mod gate_registry;
pub mod generated;
pub mod lookup;
pub mod matrices;
pub mod matrix_ops;
pub mod optimized;
pub mod standard;

// Re-export commonly used items
pub use standard::*;

// Re-export compile-time cache
pub use compile_time_cache::{CommonAngles, UniversalCache, VQEAngles};

// Re-export enhanced cache with generated matrices
pub use generated::{EnhancedUniversalCache, GeneratedAngleCache};

// Re-export matrix operations
pub use matrix_ops::{
    circuit_matrix, circuit_matrix_with_provider, embed_gate_matrix, embed_gate_matrix_vec,
    is_hermitian, is_unitary, matrix_adjoint, matrix_multiply, matrix_to_vec, matrix_trace,
    tensor_product, vec_to_matrix_2x2,
};

// Re-export custom gates
pub use custom::{
    CustomGate, CustomGateBuilder, CustomGateError, ParametricCustomGate,
    ParametricCustomGateBuilder,
};
pub use gate_registry::GateRegistry;
