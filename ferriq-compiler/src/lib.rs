//! Circuit optimization and compilation for Ferriq
//!
//! This crate has optimization passes and tools for quantum circuits:
//! - gate fusion, which combines adjacent single-qubit gates
//! - dead code elimination, which removes gates that don't affect the output
//! - gate commutation, which reorders commuting gates to reduce depth
//! - template substitution, which matches gate sequences and replaces them
//! - lazy evaluation, which computes gate matrices only when needed
//! - circuit simplification, which reduces gate count and depth
//! - gate decomposition, which translates gates to other basis sets
//! - matrix operations for quantum gates
//! - circuit analysis: statistics, resource estimation and parallelism
//!
//! # Optimization pipeline
//!
//! The compiler module runs several passes in a pipeline, repeating them until
//! the circuit stops changing:
//!
//! ```ignore
//! use ferriq_compiler::{CompilerBuilder, passes::*};
//! use ferriq_core::Circuit;
//! use std::sync::Arc;
//!
//! // Create an optimization pipeline
//! let compiler = CompilerBuilder::new()
//!     .add_pass(Arc::new(DeadCodeElimination::new()))
//!     .add_pass(Arc::new(GateCommutation::new()))
//!     .add_pass(Arc::new(GateFusion::new()))
//!     .add_pass(Arc::new(TemplateSubstitution::new()))
//!     .max_iterations(10)
//!     .build();
//!
//! // Optimize a circuit
//! let mut circuit = Circuit::new(3);
//! // ... add gates ...
//! let result = compiler.compile(&mut circuit)?;
//! println!("Optimized: {} gates removed", result.pass_stats.len());
//! ```
//!
//! # Gate decomposition
//!
//! The decomposition module translates circuits into other basis gate sets:
//!
//! ```ignore
//! use ferriq_compiler::decomposition::{DecompositionConfig, BasisGateSet, UniversalDecomposer};
//!
//! // Configure decomposition to IBM basis
//! let config = DecompositionConfig {
//!     basis: BasisGateSet::IBM,
//!     optimization_level: 2,
//!     fidelity_threshold: 0.9999,
//!     ..Default::default()
//! };
//!
//! // Create decomposer and decompose gates
//! let decomposer = UniversalDecomposer::new(config);
//! let result = decomposer.decompose_gate(&gate)?;
//! ```
//!
//! # Circuit analysis
//!
//! The analysis module reports gate statistics, resource estimates and how
//! much of a circuit can run in parallel:
//!
//! ```ignore
//! use ferriq_compiler::CircuitAnalysis;
//! use ferriq_core::Circuit;
//!
//! // Analyze a circuit
//! let circuit = Circuit::new(3);
//! // ... add gates ...
//! let analysis = CircuitAnalysis::analyze(&circuit)?;
//!
//! println!("{}", analysis);
//! // Prints:
//! // - Gate statistics (counts by type, depth)
//! // - Resource estimates (memory, time)
//! // - Parallelism analysis (layers, parallelism factor)
//! ```
//!
//! # Adaptive compilation
//!
//! The adaptive pipeline picks optimization passes from the circuit's
//! characteristics:
//!
//! ```ignore
//! use ferriq_compiler::adaptive_pipeline::AdaptiveCompiler;
//! use ferriq_core::Circuit;
//!
//! let mut circuit = Circuit::new(5);
//! // ... add gates ...
//!
//! // Adaptive compiler analyzes the circuit and selects optimal passes
//! let adaptive = AdaptiveCompiler::new().with_verbose(true);
//! let compiler = adaptive.create_for_circuit(&circuit);
//! compiler.compile(&mut circuit)?;
//! ```
//!
//! # Hardware-aware compilation
//!
//! Optimize circuits for specific quantum hardware platforms:
//!
//! ```ignore
//! use ferriq_compiler::hardware_aware::{HardwareType, CostModel};
//! use ferriq_core::Circuit;
//!
//! let circuit = Circuit::new(3);
//! let cost_model = CostModel::new(HardwareType::IBM);
//! let cost = cost_model.circuit_cost(&circuit);
//! println!("Circuit cost on IBM hardware: {}", cost);
//! ```
//!
//! # Compilation caching
//!
//! Cache compilation results so the same circuit isn't optimized twice:
//!
//! ```ignore
//! use ferriq_compiler::{CachedCompiler, pipeline::{create_compiler, OptimizationLevel}};
//! use ferriq_core::Circuit;
//!
//! let compiler = create_compiler(OptimizationLevel::O2);
//! let mut cached_compiler = CachedCompiler::new(compiler, 100);
//!
//! let mut circuit = Circuit::new(5);
//! // ... add gates ...
//!
//! // First compilation - cache miss
//! let result1 = cached_compiler.compile(&mut circuit)?;
//! assert!(!result1.is_cached());
//!
//! // Second compilation of same circuit - cache hit!
//! let result2 = cached_compiler.compile(&mut circuit)?;
//! assert!(result2.is_cached());
//!
//! // View cache statistics
//! let stats = cached_compiler.cache().statistics();
//! println!("Hit rate: {:.1}%", stats.hit_rate());
//! ```
//!
//! # Execution planning
//!
//! Build execution plans that schedule gates and run them in parallel:
//!
//! ```ignore
//! use ferriq_compiler::execution_plan::ExecutionPlanner;
//! use ferriq_core::Circuit;
//!
//! let circuit = Circuit::new(5);
//! // ... add gates ...
//!
//! // Generate execution plan
//! let planner = ExecutionPlanner::new();
//! let plan = planner.generate_plan(&circuit);
//!
//! println!("Circuit depth: {} layers", plan.depth);
//! println!("Parallelism factor: {:.2}x", plan.parallelism_factor);
//! println!("Estimated time: {:.2} µs", plan.total_time);
//!
//! // Visualize execution layers
//! for (i, layer) in plan.layers.iter().enumerate() {
//!     println!("Layer {}: {} gates on {} qubits",
//!         i, layer.gates.len(), layer.qubits.len());
//! }
//! ```

pub mod adaptive_pipeline;
pub mod analysis;
pub mod cache;
pub mod cached_compiler;
pub mod circuit_analysis_pass;
pub mod compiler;
pub mod decomposition;
pub mod egraph;
pub mod execution_plan;
pub mod fusion;
pub mod fusion_cache;
pub mod hardware_aware;
pub mod lazy;
pub mod matrix_computation;
pub mod matrix_utils;
pub mod passes;
pub mod pipeline;

pub use adaptive_pipeline::{AdaptiveCompiler, MultiLevelOptimizer};
pub use analysis::{CircuitAnalysis, GateStatistics, ResourceEstimate};
pub use cache::{CacheStatistics, CircuitFingerprint, CompilationCache, SharedCompilationCache};
pub use cached_compiler::{CachedCompiler, CachedOptimizationResult, SharedCachedCompiler};
pub use circuit_analysis_pass::{CircuitCharacteristics, CircuitSize};
pub use compiler::{Compiler, CompilerBuilder, CompilerConfig};
pub use decomposition::{
    BasisGate, BasisGateSet, Decomposer, DecompositionConfig, DecompositionResult,
    UniversalDecomposer,
};
pub use egraph::EqualitySaturation;
pub use execution_plan::{ExecutionLayer, ExecutionPlan, ExecutionPlanner, ResourceRequirements};
pub use fusion::{fuse_gates_with_cache, fuse_single_qubit_gates, FusedGate, FusionConfig};
pub use fusion_cache::FusionStructureCache;
pub use hardware_aware::{
    CostModel, GoogleHardware, HardwareModel, HardwareType, IBMHardware, IonQHardware,
};
pub use lazy::{LazyConfig, LazyExecutor, LazyGate};
pub use matrix_computation::{
    controlled_gate_2x2, controlled_gate_4x4, decompose_zyz, doubly_controlled_gate_2x2,
    gate_fidelity_2x2, tensor_product_2x2, tensor_product_4x4, DynamicMatrix, Matrix2, Matrix4,
    Matrix8,
};
pub use passes::{OptimizationPass, OptimizationResult, PassStatistics};
pub use pipeline::{
    create_compiler, create_compiler_with_fusion_cache, create_o3_egraph_compiler,
    OptimizationLevel, PipelineBuilder,
};
