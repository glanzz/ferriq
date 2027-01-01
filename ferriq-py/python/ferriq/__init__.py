"""
Ferriq: an exact state-vector quantum simulator
===============================================

Ferriq is a quantum simulator written in Rust, and this package is its
Python bindings. It builds and simulates circuits, models noise, and has
experimental hardware backends.

Quick start
-----------

Create and simulate a simple Bell state::

    import ferriq
    
    # Build circuit
    builder = ferriq.CircuitBuilder(2)
    builder.h(0)
    builder.cx(0, 1)
    circuit = builder.build()
    
    # Simulate
    config = ferriq.SimulatorConfig(shots=1000)
    simulator = ferriq.Simulator(config)
    result = simulator.run(circuit)
    print(result.state_vector)

Modules
-------

- :mod:`ferriq.gates`: Quantum gate library (Pauli, Hadamard, CNOT, etc.)
- :mod:`ferriq.noise`: Noise models for quantum simulations
- :mod:`ferriq.simulation`: Quantum circuit simulator
- :mod:`ferriq.visualization`: Plotting and visualization utilities

Core classes
------------

Circuit
    Immutable quantum circuit representation
CircuitBuilder
    Builder for constructing quantum circuits
Simulator
    Quantum circuit simulator
HardwareNoiseModel
    Noise model of a hardware device

For more information, see https://github.com/glanzz/ferriq
"""

from ._ferriq import (
    __version__,
    __author__,
    __doc__,
    # Core types
    Circuit,
    CircuitBuilder,
    QubitId,
    Parameter,
    # Exceptions
    QuantumException,
    InvalidQubitError,
    InvalidGateError,
    InvalidParameterError,
    # OpenQASM import
    QasmError,
    QasmProgram,
    parse_qasm,
    # Compiler
    Compiler,
    OptimizationLevel,
    CircuitAnalysis,
    # Backend
    BackendResult,
    JobStatus,
    BackendType,
    LocalSimulatorConfig,
    LocalSimulatorBackend,
    # IBM Quantum (optional)
    IBMConfig,
    IBMQuantumBackend,
)

from .gates import (
    # Single-qubit gates
    HGate, XGate, YGate, ZGate,
    SGate, SdgGate, TGate, TdgGate,
    SXGate, SXdgGate,
    
    # Parameterized single-qubit gates
    RXGate, RYGate, RZGate, PhaseGate, U3Gate,
    
    # Two-qubit gates
    CXGate, CZGate, # CYGate, CHGate,
    SwapGate, iSwapGate, ECRGate,
    
    # Parameterized two-qubit gates
    RXXGate, RYYGate, RZZGate, CPhaseGate,
    
    # Three-qubit gates
    ToffoliGate, CCZGate, FredkinGate,
    
    # Custom gates
    CustomGate,
    
    # Factory functions
    h, x, y, z, s, sdg, t, tdg, sx, sxdg,
    rx, ry, rz, phase, u3,
    cx, cz, # cy, ch, 
    swap, iswap, ecr,
    rxx, ryy, rzz, cphase,
    toffoli, ccz, fredkin, custom,
)

from .noise import (
    DepolarizingChannel,
    AmplitudeDamping,
    PhaseDamping,
    ReadoutError,
    HardwareNoiseModel,
)

from .simulation import (
    Simulator,
    SimulatorConfig,
    SimulationResult,
)

from .visualization import (
    plot_histogram,
    plot_bloch_vector,
)

__all__ = [
    "__version__",
    "__author__",
    "__doc__",
    "Circuit",
    "CircuitBuilder",
    "QubitId",
    "Parameter",
    "QuantumException",
    "InvalidQubitError",
    "InvalidGateError",
    "InvalidParameterError",
    "QasmError",
    "QasmProgram",
    "parse_qasm",
    
    # Gates
    "HGate", "XGate", "YGate", "ZGate",
    "SGate", "SdgGate", "TGate", "TdgGate",
    "SXGate", "SXdgGate",
    "RXGate", "RYGate", "RZGate", "PhaseGate", "U3Gate",
    "CXGate", "CZGate", # "CYGate", "CHGate",
    "SwapGate", "iSwapGate", "ECRGate",
    "RXXGate", "RYYGate", "RZZGate", "CPhaseGate",
    "ToffoliGate", "CCZGate", "FredkinGate",
    "CustomGate",
    
    # Factory functions
    "h", "x", "y", "z", "s", "sdg", "t", "tdg", "sx", "sxdg",
    "rx", "ry", "rz", "phase", "u3",
    "cx", "cz", # "cy", "ch", 
    "swap", "iswap", "ecr",
    "rxx", "ryy", "rzz", "cphase",
    "toffoli", "ccz", "fredkin", "custom",

    # Noise
    "DepolarizingChannel",
    "AmplitudeDamping",
    "PhaseDamping",
    "ReadoutError",
    "HardwareNoiseModel",
    
    # Simulation
    "Simulator",
    "SimulatorConfig",
    "SimulationResult",
    
    # Compiler
    "Compiler",
    "OptimizationLevel",
    "CircuitAnalysis",
    
    # Backend
    "BackendResult",
    "JobStatus",
    "BackendType",
    "LocalSimulatorConfig",
    "LocalSimulatorBackend",
    "IBMConfig",
    "IBMQuantumBackend",
    
    # Visualization
    "plot_histogram",
    "plot_bloch_vector",
]


