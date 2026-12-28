//! Parallel execution strategies

use crate::execution_engine::config::ParallelStrategy;
use crate::execution_engine::error::{ExecutionError, Result};
use ferriq_core::{Circuit, GateOp};
use ferriq_state::AdaptiveState;

/// Parallel executor for quantum circuits
pub struct ParallelExecutor {
    strategy: ParallelStrategy,
}

impl ParallelExecutor {
    pub fn new(strategy: ParallelStrategy) -> Self {
        Self { strategy }
    }

    /// Execute circuit with parallel gate execution
    pub fn execute<F>(
        &self,
        circuit: &Circuit,
        state: &mut AdaptiveState,
        apply_gate: F,
    ) -> Result<()>
    where
        F: FnMut(&GateOp, &mut AdaptiveState) -> Result<()> + Send + Sync,
    {
        match self.strategy {
            ParallelStrategy::LayerBased => self.execute_layer_based(circuit, state, apply_gate),
            ParallelStrategy::DataParallel => {
                self.execute_data_parallel(circuit, state, apply_gate)
            },
            ParallelStrategy::Hybrid => self.execute_hybrid(circuit, state, apply_gate),
            ParallelStrategy::TaskBased => self.execute_task_based(circuit, state, apply_gate),
        }
    }

    /// Execute gates in parallel layers
    ///
    /// Gates run one at a time, even when a layer holds several. The
    /// threads work inside a single gate instead: once the state reaches
    /// `ExecutionConfig::parallel_threshold` amplitudes, a kernel such as
    /// `apply_single_qubit_dense` splits the amplitude array into chunks
    /// and updates them on rayon's threads.
    ///
    /// Running the gates in circuit order is a valid layer-by-layer order,
    /// so no execution plan is built: building one cost time and memory on
    /// every run and changed nothing about the work done. Build the plan
    /// here once gates in the same layer run concurrently.
    fn execute_layer_based<F>(
        &self,
        circuit: &Circuit,
        state: &mut AdaptiveState,
        mut apply_gate: F,
    ) -> Result<()>
    where
        F: FnMut(&GateOp, &mut AdaptiveState) -> Result<()>,
    {
        // A gate's layer is one past the latest layer on any of its qubits.
        // It is tracked only so a failure reports the same layer number the
        // execution plan would give.
        let mut next_free = vec![0usize; circuit.num_qubits()];
        for op in circuit.operations() {
            let layer = op
                .qubits()
                .iter()
                .filter_map(|q| next_free.get(q.index()).copied())
                .max()
                .unwrap_or(0);
            for q in op.qubits() {
                if let Some(slot) = next_free.get_mut(q.index()) {
                    *slot = layer + 1;
                }
            }
            apply_gate(op, state).map_err(|e| ExecutionError::ParallelExecutionFailed {
                layer,
                reason: format!("{}", e),
            })?;
        }
        Ok(())
    }

    /// Execute with data parallelism (parallelize within gate application)
    fn execute_data_parallel<F>(
        &self,
        circuit: &Circuit,
        state: &mut AdaptiveState,
        mut apply_gate: F,
    ) -> Result<()>
    where
        F: FnMut(&GateOp, &mut AdaptiveState) -> Result<()>,
    {
        // Sequential gate execution, parallelism happens inside gate application
        for op in circuit.operations() {
            apply_gate(op, state)?;
        }
        Ok(())
    }

    /// Hybrid: combine layer and data parallelism
    fn execute_hybrid<F>(
        &self,
        circuit: &Circuit,
        state: &mut AdaptiveState,
        apply_gate: F,
    ) -> Result<()>
    where
        F: FnMut(&GateOp, &mut AdaptiveState) -> Result<()>,
    {
        // For now, same as layer-based
        // TODO: Add data parallelism within layers
        self.execute_layer_based(circuit, state, apply_gate)
    }

    /// Task-based parallelism with work stealing
    fn execute_task_based<F>(
        &self,
        circuit: &Circuit,
        state: &mut AdaptiveState,
        apply_gate: F,
    ) -> Result<()>
    where
        F: FnMut(&GateOp, &mut AdaptiveState) -> Result<()>,
    {
        // For now, same as layer-based
        // TODO: Implement work-stealing task queue
        self.execute_layer_based(circuit, state, apply_gate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferriq_core::QubitId;
    use ferriq_gates::standard::{Hadamard, PauliX};
    use std::sync::Arc;

    fn make_circuit() -> Circuit {
        let mut c = Circuit::new(2);
        c.add_gate(Arc::new(Hadamard), &[QubitId::new(0)]).unwrap();
        c.add_gate(Arc::new(PauliX), &[QubitId::new(1)]).unwrap();
        c
    }

    fn no_op_gate_fn(_gate_op: &ferriq_core::GateOp, _state: &mut AdaptiveState) -> Result<()> {
        Ok(())
    }

    #[test]
    fn test_parallel_executor_creation() {
        let executor = ParallelExecutor::new(ParallelStrategy::LayerBased);
        assert_eq!(executor.strategy, ParallelStrategy::LayerBased);
    }

    #[test]
    fn test_data_parallel_strategy() {
        let executor = ParallelExecutor::new(ParallelStrategy::DataParallel);
        let circuit = make_circuit();
        let mut state = AdaptiveState::new(2).unwrap();
        let result = executor.execute(&circuit, &mut state, no_op_gate_fn);
        assert!(result.is_ok());
    }

    #[test]
    fn test_hybrid_strategy() {
        let executor = ParallelExecutor::new(ParallelStrategy::Hybrid);
        let circuit = make_circuit();
        let mut state = AdaptiveState::new(2).unwrap();
        let result = executor.execute(&circuit, &mut state, no_op_gate_fn);
        assert!(result.is_ok());
    }

    #[test]
    fn test_task_based_strategy() {
        let executor = ParallelExecutor::new(ParallelStrategy::TaskBased);
        let circuit = make_circuit();
        let mut state = AdaptiveState::new(2).unwrap();
        let result = executor.execute(&circuit, &mut state, no_op_gate_fn);
        assert!(result.is_ok());
    }

    #[test]
    fn test_layer_based_strategy() {
        let executor = ParallelExecutor::new(ParallelStrategy::LayerBased);
        let circuit = make_circuit();
        let mut state = AdaptiveState::new(2).unwrap();
        let result = executor.execute(&circuit, &mut state, no_op_gate_fn);
        assert!(result.is_ok());
    }

    #[test]
    fn test_empty_circuit_all_strategies() {
        let circuit = Circuit::new(1);
        let mut state = AdaptiveState::new(1).unwrap();
        for strategy in &[
            ParallelStrategy::LayerBased,
            ParallelStrategy::DataParallel,
            ParallelStrategy::Hybrid,
            ParallelStrategy::TaskBased,
        ] {
            let executor = ParallelExecutor::new(*strategy);
            assert!(executor
                .execute(&circuit, &mut state, no_op_gate_fn)
                .is_ok());
        }
    }

    #[test]
    fn test_layer_based_runs_gates_in_circuit_order() {
        let mut circuit = Circuit::new(3);
        circuit
            .add_gate(Arc::new(Hadamard), &[QubitId::new(2)])
            .unwrap();
        circuit
            .add_gate(Arc::new(PauliX), &[QubitId::new(0)])
            .unwrap();
        circuit
            .add_gate(Arc::new(Hadamard), &[QubitId::new(2)])
            .unwrap();
        circuit
            .add_gate(Arc::new(PauliX), &[QubitId::new(1)])
            .unwrap();

        let executor = ParallelExecutor::new(ParallelStrategy::LayerBased);
        let mut state = AdaptiveState::new(3).unwrap();
        let mut seen = Vec::new();
        executor
            .execute(&circuit, &mut state, |op, _| {
                seen.push(op.qubits()[0].index());
                Ok(())
            })
            .unwrap();
        assert_eq!(seen, vec![2, 0, 2, 1]);
    }

    /// Two- and three-qubit gates take the layer after the latest one on
    /// any of their qubits. Check every gate's reported layer against the
    /// compiler's execution plan on a circuit mixing 1, 2 and 3-qubit gates.
    #[test]
    fn test_layer_based_error_layers_match_plan_for_multi_qubit_gates() {
        use ferriq_compiler::execution_plan::ExecutionPlanner;
        use ferriq_gates::standard::{CNot, Toffoli};

        let q = QubitId::new;
        let mut circuit = Circuit::new(4);
        circuit.add_gate(Arc::new(Hadamard), &[q(0)]).unwrap(); // layer 0
        circuit.add_gate(Arc::new(Hadamard), &[q(1)]).unwrap(); // layer 0
        circuit.add_gate(Arc::new(CNot), &[q(0), q(1)]).unwrap(); // layer 1
        circuit.add_gate(Arc::new(PauliX), &[q(3)]).unwrap(); // layer 0
        circuit
            .add_gate(Arc::new(Toffoli), &[q(1), q(3), q(2)])
            .unwrap(); // layer 2
        circuit.add_gate(Arc::new(PauliX), &[q(0)]).unwrap(); // layer 2
        circuit.add_gate(Arc::new(CNot), &[q(2), q(0)]).unwrap(); // layer 3

        let plan = ExecutionPlanner::new().generate_optimized_plan(&circuit);
        let mut plan_layer = vec![usize::MAX; circuit.len()];
        for (layer, l) in plan.layers.iter().enumerate() {
            for &g in &l.gates {
                plan_layer[g] = layer;
            }
        }
        assert_eq!(plan_layer, vec![0, 0, 1, 0, 2, 2, 3]);

        let executor = ParallelExecutor::new(ParallelStrategy::LayerBased);
        for (failing, &want) in plan_layer.iter().enumerate() {
            let mut state = AdaptiveState::new(4).unwrap();
            let mut calls = 0;
            let result = executor.execute(&circuit, &mut state, |_, _| {
                calls += 1;
                if calls == failing + 1 {
                    Err(ExecutionError::Internal("fail here".to_string()))
                } else {
                    Ok(())
                }
            });
            match result {
                Err(ExecutionError::ParallelExecutionFailed { layer, .. }) => {
                    assert_eq!(layer, want, "gate {failing}")
                },
                other => panic!("Expected ParallelExecutionFailed, got {:?}", other),
            }
        }
    }

    #[test]
    fn test_layer_based_error_reports_the_gates_layer() {
        // H(0), X(1) share layer 0; the second H(0) is in layer 1.
        let mut circuit = make_circuit();
        circuit
            .add_gate(Arc::new(Hadamard), &[QubitId::new(0)])
            .unwrap();

        let executor = ParallelExecutor::new(ParallelStrategy::LayerBased);
        let mut state = AdaptiveState::new(2).unwrap();
        let mut calls = 0;
        let result = executor.execute(&circuit, &mut state, |_, _| {
            calls += 1;
            if calls == 3 {
                Err(ExecutionError::Internal("third gate".to_string()))
            } else {
                Ok(())
            }
        });
        match result {
            Err(ExecutionError::ParallelExecutionFailed { layer, .. }) => assert_eq!(layer, 1),
            other => panic!("Expected ParallelExecutionFailed, got {:?}", other),
        }
    }

    #[test]
    fn test_layer_based_propagates_gate_error() {
        // When a gate application returns an error, it should be wrapped as
        // ParallelExecutionFailed and propagated up.
        let executor = ParallelExecutor::new(ParallelStrategy::LayerBased);
        let circuit = make_circuit();
        let mut state = AdaptiveState::new(2).unwrap();

        let error_gate_fn = |_gate_op: &ferriq_core::GateOp, _state: &mut AdaptiveState| {
            Err(ExecutionError::Internal("simulated gate failure".to_string()))
        };

        let result = executor.execute(&circuit, &mut state, error_gate_fn);
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionError::ParallelExecutionFailed { layer: _, reason } => {
                assert!(reason.contains("simulated gate failure"));
            },
            other => panic!("Expected ParallelExecutionFailed, got {:?}", other),
        }
    }
}
