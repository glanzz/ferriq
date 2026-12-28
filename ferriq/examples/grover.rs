//! Grover's search on 3 qubits.
//!
//! Run with: cargo run -p ferriq --example grover
//!
//! Grover's algorithm finds one "marked" item among N unsorted items in about
//! √N steps, where a classical search needs about N/2 on average. Here
//! N = 2³ = 8 basis states and the marked state is |101⟩. Each Grover
//! iteration (oracle, then diffusion) moves amplitude from the other states
//! onto the marked one. After 2 iterations, |101⟩ is measured with
//! probability sin²(5θ) ≈ 94.5%, where θ = asin(1/√8).
//!
//! Bit ordering: qubit 0 is the rightmost character of a bitstring, so
//! "101" means qubits 0 and 2 are 1 and qubit 1 is 0.

use ferriq::QuantumCircuit;

const N_QUBITS: usize = 3;
const MARKED: usize = 0b101; // the state we search for (index 5)
const ITERATIONS: usize = 2; // optimal for N = 8: round(π/4 · √8 − 1/2) = 2

/// Apply X to every qubit that is 0 in `MARKED`. This maps |MARKED⟩ to
/// |111⟩, the only state a CCZ acts on.
fn flip_zero_bits(qc: &mut QuantumCircuit) {
    for n in 0..qc.num_qubits() {
        if (MARKED >> n) & 1 == 0 {
            qc.x(n);
        }
    }
}

/// Oracle: flip the sign of the marked state's amplitude (|101⟩ → −|101⟩)
/// and leave every other state alone. The sign flip doesn't change any
/// probability on its own, but diffusion turns it into a larger amplitude.
fn oracle(qc: &mut QuantumCircuit) {
    flip_zero_bits(qc);
    ccz(qc, 0, 1, 2);
    flip_zero_bits(qc);
}

/// Diffusion ("inversion about the mean"): reflect every amplitude about the
/// average amplitude. After the oracle, the marked amplitude is negative and
/// far below the mean, so reflecting makes it much larger and the others
/// smaller. As an operator this is 2|s⟩⟨s| − I, with |s⟩ the uniform
/// superposition.
fn diffusion(qc: &mut QuantumCircuit) {
    for q in 0..qc.num_qubits() {
        qc.h(q);
        qc.x(q);
    }

    ccz(qc, 0, 1, 2);

    for q in 0..qc.num_qubits() {
        qc.x(q);
        qc.h(q);
    }
}

/// Doubly controlled Z, built from the existing gate set. H on the target
/// turns Z into X (H·X·H = Z), so H · CCX · H = CCZ. CCZ flips the sign of
/// |111⟩ only, and is symmetric: any qubit can serve as the "target".
fn ccz(qc: &mut QuantumCircuit, c1: usize, c2: usize, target: usize) {
    qc.h(target);
    qc.ccx(c1, c2, target);
    qc.h(target);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut qc = QuantumCircuit::new(N_QUBITS);

    // Step 1: uniform superposition. Every state starts with amplitude 1/√8.
    for q in 0..N_QUBITS {
        qc.h(q);
    }

    // Step 2: Grover iterations. Each one rotates the state toward |101⟩.
    // Doing more than the optimum overshoots, and the probability drops again.
    for _ in 0..ITERATIONS {
        oracle(&mut qc);
        diffusion(&mut qc);
    }

    // Step 3: sampled counts. These are random samples, so the numbers
    // vary from run to run (about ±0.7% for 1024 shots).
    let result = qc.simulate_with_shots(1024)?;
    let counts = result.measurements.expect("shots > 0 always yields counts");
    println!("Grover state counts ({} shots):", counts.total_shots());
    for (bitstring, count) in counts.sorted() {
        let pct = counts.probability(bitstring) * 100.0;
        println!("  |{bitstring}⟩: {count} ({pct:.1}%)");
    }

    // Step 4: the exact probability from the state vector (no sampling noise)
    // compared with theory: P = sin²((2k + 1)·θ) with θ = asin(1/√N).
    let exact = qc.probabilities()?[MARKED];
    let theta = (1.0 / (1 << N_QUBITS) as f64).sqrt().asin();
    let theory = ((2 * ITERATIONS + 1) as f64 * theta).sin().powi(2);

    println!("P(|{MARKED:03b}⟩) exact = {exact:.12}, theory = {theory:.12}");
    assert!((exact - theory).abs() < 1e-10, "exact {exact} vs theory {theory}");
    Ok(())
}
