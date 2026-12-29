//! Quantum teleportation on 3 qubits.
//!
//! Run with: cargo run -p ferriq --example teleportation
//!
//! Teleportation moves the *state* of one qubit onto another qubit. The qubit
//! itself doesn't travel, and the original loses its state along the way
//! (quantum states can't be copied). The three qubits are:
//!
//! - qubit 0: the message, holding the state we want to send
//! - qubit 1: the sender's half of an entangled pair
//! - qubit 2: the receiver's half, where the state ends up
//!
//! Bit ordering: qubit 0 is the rightmost character of a bitstring, so
//! "001" means qubit 0 is 1 and qubits 1 and 2 are 0.

use ferriq::QuantumCircuit;

const THETA: f64 = 0.7; // angle of the state we teleport

/// Entangle qubits 1 and 2 into a Bell pair, the resource teleportation uses
/// up. H puts qubit 1 in an equal superposition of 0 and 1, and CNOT flips
/// qubit 2 whenever qubit 1 is 1. The result is (|00⟩ + |11⟩)/√2: each qubit
/// alone looks random, but measuring both always gives the same value.
fn bell_pair(qc: &mut QuantumCircuit) {
    qc.h(1);
    qc.cnot(1, 2);
}

/// Rotate qubits 0 and 1 into the Bell basis. These are the `bell_pair` gates
/// in reverse order, so they undo that kind of entanglement: each of the four
/// Bell states becomes one of 00, 01, 10 or 11. Measuring qubits 0 and 1 now
/// would tell the sender which correction the receiver needs.
fn bell_basis(qc: &mut QuantumCircuit) {
    qc.cnot(0, 1);
    qc.h(0);
}

/// Fix up qubit 2 so that it holds the message state.
///
/// In the textbook protocol the sender measures qubits 0 and 1 and sends the
/// two resulting bits to the receiver, who applies X if qubit 1 gave 1 and Z
/// if qubit 0 gave 1. Ferriq has no mid-circuit measurement yet, so we use
/// the deferred measurement principle: "measure a qubit, then apply a gate if
/// the result is 1" gives the same statistics as a gate controlled by that
/// qubit, with the measurement left until the end (or skipped).
fn corrections(qc: &mut QuantumCircuit) {
    // X correction: swaps qubit 2's 0 and 1 amplitudes back if qubit 1 is 1.
    qc.cnot(1, 2);
    // Z correction: restores the sign of qubit 2's 1 amplitude if qubit 0 is 1.
    qc.cz(0, 2);
}

/// Probability of getting 1 when measuring only `qubit`, ignoring the others.
///
/// `probs` has one entry per basis state of the whole circuit, and bit `qubit`
/// of the index is that qubit's value. Adding up every entry where the bit is
/// 1 gives the probability for that qubit alone.
fn prob_one(probs: &[f64], qubit: usize) -> f64 {
    let mut total = 0.0;
    for (i, p) in probs.iter().enumerate() {
        if (i >> qubit) & 1 == 1 {
            total += p;
        }
    }
    total
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut qc = QuantumCircuit::new(3);

    // Step 1: prepare the message on qubit 0. RY(θ) turns |0⟩ into
    // cos(θ/2)|0⟩ + sin(θ/2)|1⟩. Record P(q0 = 1) before teleporting.
    qc.ry(THETA, 0);
    let prob = qc.probabilities()?;
    let before = prob_one(&prob, 0);

    // Step 2: teleport the state from qubit 0 to qubit 2.
    bell_pair(&mut qc);
    bell_basis(&mut qc);
    corrections(&mut qc);

    // Step 3: read out qubit 2. The circuit has changed, so simulate it again.
    let prob = qc.probabilities()?;
    let after = prob_one(&prob, 2);

    // Step 4: compare with theory. A probability is an amplitude squared, so
    // P(1) = sin²(θ/2). These values are exact, with no sampling noise.
    let theory = (THETA / 2.0).sin().powi(2);
    println!("Teleported the state of qubit 0 to qubit 2.");
    println!("The probability of measuring 1 should be the same before and after:");
    println!("Before: {before:.4}, After: {after:.4}, Theory: {theory:.4}");
    assert!((after - theory).abs() < 1e-10, "after {after} vs theory {theory}");

    // Step 5: check the sign too. Squaring hides the sign of an amplitude, so
    // step 4 would pass even without the Z correction. Undoing the preparation
    // on qubit 2 returns it to |0⟩ only if the whole state arrived intact.
    qc.ry(-THETA, 2);
    let prob = qc.probabilities()?;
    let undone = prob_one(&prob, 2);
    assert!(undone.abs() < 1e-10, "undone {undone}, expected 0");

    Ok(())
}
