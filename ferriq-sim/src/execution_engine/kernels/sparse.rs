//! Sparse state gate application kernels

use super::Matrix2x2;
use crate::execution_engine::error::Result;
use ferriq_state::SparseAmplitudeMap as AHashMap;
use num_complex::Complex64;

/// Squared-magnitude cutoff below which an amplitude is treated as zero.
///
/// This exists to keep genuinely dead entries out of the sparse map; it must
/// sit far below the 1e-12 accuracy the cross-validated benchmark suite
/// certifies. The previous value (1e-15, i.e. |amp| < 3e-8) truncated real
/// amplitudes and showed up as ~1e-9 errors in 16-qubit VQE energies.
const AMPLITUDE_CUTOFF: f64 = 1e-28;

/// Start the output map at the input's size, so the common case of a gate
/// that keeps the number of nonzero amplitudes about the same never
/// rehashes, without reserving the 2x to 8x a full spread would need.
#[inline]
fn output_map(len: usize) -> AHashMap {
    AHashMap::with_capacity_and_hasher(len, Default::default())
}

/// Multiply every stored amplitude by `diag[local(idx)]` in place.
///
/// A diagonal gate (RZ, phase, CZ, CP, RZZ, CCZ, ...) never moves an
/// amplitude to another basis state, so it needs no second map: the update
/// is one pass over the entries with no allocation.
#[inline]
fn apply_diagonal_in_place(
    amplitudes: &mut AHashMap,
    diag: &[Complex64],
    local: impl Fn(u64) -> usize,
) {
    amplitudes.retain(|&idx, amp| {
        *amp *= diag[local(idx)];
        amp.norm_sqr() > AMPLITUDE_CUTOFF
    });
}

#[inline]
fn get_or_zero(amplitudes: &AHashMap, idx: u64) -> Complex64 {
    amplitudes
        .get(&idx)
        .copied()
        .unwrap_or(Complex64::new(0.0, 0.0))
}

/// Apply a single-qubit gate to a sparse state
pub fn apply_single_qubit_sparse(
    gate: &Matrix2x2,
    qubit: usize,
    amplitudes: &mut AHashMap,
    _num_qubits: usize,
) -> Result<()> {
    let mask = 1u64 << qubit;
    let zero = Complex64::new(0.0, 0.0);

    if gate[0][1] == zero && gate[1][0] == zero {
        let diag = [gate[0][0], gate[1][1]];
        apply_diagonal_in_place(amplitudes, &diag, |idx| ((idx & mask) != 0) as usize);
        return Ok(());
    }

    let mut new_amplitudes = output_map(amplitudes.len());

    // Each pair (idx0, idx1) is computed once: from idx0 when it is stored,
    // otherwise from idx1.
    for &idx in amplitudes.keys() {
        if idx & mask != 0 && amplitudes.contains_key(&(idx & !mask)) {
            continue;
        }
        let idx0 = idx & !mask; // Clear qubit bit
        let idx1 = idx | mask; // Set qubit bit

        let amp0 = get_or_zero(amplitudes, idx0);
        let amp1 = get_or_zero(amplitudes, idx1);

        let new0 = gate[0][0] * amp0 + gate[0][1] * amp1;
        let new1 = gate[1][0] * amp0 + gate[1][1] * amp1;

        if new0.norm_sqr() > AMPLITUDE_CUTOFF {
            new_amplitudes.insert(idx0, new0);
        }
        if new1.norm_sqr() > AMPLITUDE_CUTOFF {
            new_amplitudes.insert(idx1, new1);
        }
    }

    *amplitudes = new_amplitudes;
    Ok(())
}

/// Whether `idx` is the first stored member of its group.
///
/// `members` lists the group's basis indices in local order, and `local` is
/// `idx`'s position in it. Processing a group only from its first stored
/// member visits every group once without building a set of groups.
#[inline]
fn is_first_stored(amplitudes: &AHashMap, members: &[u64], local: usize) -> bool {
    members[..local]
        .iter()
        .all(|lower| !amplitudes.contains_key(lower))
}

#[inline]
fn is_diagonal<const N: usize>(gate: &[[Complex64; N]; N]) -> bool {
    let zero = Complex64::new(0.0, 0.0);
    (0..N).all(|r| (0..N).all(|c| r == c || gate[r][c] == zero))
}

/// Apply a three-qubit gate to a sparse state
///
/// The 8×8 matrix uses the standard basis ordering |q1 q2 q3⟩, i.e. matrix
/// index `m = (bit(qubit1) << 2) | (bit(qubit2) << 1) | bit(qubit3)`.
pub fn apply_three_qubit_sparse(
    gate: &[[Complex64; 8]; 8],
    qubit1: usize,
    qubit2: usize,
    qubit3: usize,
    amplitudes: &mut AHashMap,
    _num_qubits: usize,
) -> Result<()> {
    let mask1 = 1u64 << qubit1;
    let mask2 = 1u64 << qubit2;
    let mask3 = 1u64 << qubit3;
    let all_masks = mask1 | mask2 | mask3;
    let local = |idx: u64| {
        (((idx & mask1) != 0) as usize) << 2
            | (((idx & mask2) != 0) as usize) << 1
            | ((idx & mask3) != 0) as usize
    };

    if is_diagonal(gate) {
        let diag: [Complex64; 8] = std::array::from_fn(|m| gate[m][m]);
        apply_diagonal_in_place(amplitudes, &diag, local);
        return Ok(());
    }

    let mut new_amplitudes = output_map(amplitudes.len());

    for &idx in amplitudes.keys() {
        let base = idx & !all_masks;
        let mut indices = [0u64; 8];
        for (m, slot) in indices.iter_mut().enumerate() {
            let mut i = base;
            if m & 0b100 != 0 {
                i |= mask1;
            }
            if m & 0b010 != 0 {
                i |= mask2;
            }
            if m & 0b001 != 0 {
                i |= mask3;
            }
            *slot = i;
        }
        if !is_first_stored(amplitudes, &indices, local(idx)) {
            continue;
        }

        let mut amp = [Complex64::new(0.0, 0.0); 8];
        for (m, &i) in indices.iter().enumerate() {
            amp[m] = get_or_zero(amplitudes, i);
        }

        for (out_idx, &idx) in indices.iter().enumerate() {
            let mut sum = Complex64::new(0.0, 0.0);
            for (in_idx, &a) in amp.iter().enumerate() {
                sum += gate[out_idx][in_idx] * a;
            }

            if sum.norm_sqr() > AMPLITUDE_CUTOFF {
                new_amplitudes.insert(idx, sum);
            }
        }
    }

    *amplitudes = new_amplitudes;
    Ok(())
}

/// Apply a two-qubit gate to a sparse state
pub fn apply_two_qubit_sparse(
    gate: &[[Complex64; 4]; 4],
    qubit1: usize,
    qubit2: usize,
    amplitudes: &mut AHashMap,
    _num_qubits: usize,
) -> Result<()> {
    let mask1 = 1u64 << qubit1;
    let mask2 = 1u64 << qubit2;
    let local = |idx: u64| (((idx & mask1) != 0) as usize) << 1 | ((idx & mask2) != 0) as usize;

    if is_diagonal(gate) {
        let diag = [gate[0][0], gate[1][1], gate[2][2], gate[3][3]];
        apply_diagonal_in_place(amplitudes, &diag, local);
        return Ok(());
    }

    let mut new_amplitudes = output_map(amplitudes.len());

    // Process each 4-dimensional subspace once, from its first stored member
    for &idx in amplitudes.keys() {
        let base = idx & !(mask1 | mask2);
        let indices = [base, base | mask2, base | mask1, base | mask1 | mask2];
        if !is_first_stored(amplitudes, &indices, local(idx)) {
            continue;
        }

        let amp = [
            get_or_zero(amplitudes, indices[0]),
            get_or_zero(amplitudes, indices[1]),
            get_or_zero(amplitudes, indices[2]),
            get_or_zero(amplitudes, indices[3]),
        ];

        for (out_idx, &idx) in indices.iter().enumerate() {
            let mut sum = Complex64::new(0.0, 0.0);
            for (in_idx, &a) in amp.iter().enumerate() {
                sum += gate[out_idx][in_idx] * a;
            }

            if sum.norm_sqr() > AMPLITUDE_CUTOFF {
                new_amplitudes.insert(idx, sum);
            }
        }
    }

    *amplitudes = new_amplitudes;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kernels as they were before the single-pass rewrite, kept as the
    /// reference: the new ones must give exactly the same map.
    mod reference {
        use super::*;

        pub fn one(gate: &Matrix2x2, qubit: usize, amps: &AHashMap) -> AHashMap {
            let mask = 1u64 << qubit;
            let mut out = AHashMap::default();
            for &idx in amps.keys() {
                let (i0, i1) = (idx & !mask, idx | mask);
                let (a0, a1) = (get_or_zero(amps, i0), get_or_zero(amps, i1));
                let n0 = gate[0][0] * a0 + gate[0][1] * a1;
                let n1 = gate[1][0] * a0 + gate[1][1] * a1;
                if n0.norm_sqr() > AMPLITUDE_CUTOFF {
                    out.insert(i0, n0);
                }
                if n1.norm_sqr() > AMPLITUDE_CUTOFF {
                    out.insert(i1, n1);
                }
            }
            out
        }

        pub fn multi<const N: usize>(
            gate: &[[Complex64; N]; N],
            masks: &[u64],
            amps: &AHashMap,
        ) -> AHashMap {
            let all: u64 = masks.iter().fold(0, |a, m| a | m);
            let bases: std::collections::HashSet<u64> = amps.keys().map(|i| i & !all).collect();
            let mut out = AHashMap::default();
            for &base in &bases {
                let idx: Vec<u64> = (0..N)
                    .map(|m| {
                        masks.iter().enumerate().fold(base, |i, (k, mask)| {
                            if m & (1 << (masks.len() - 1 - k)) != 0 {
                                i | mask
                            } else {
                                i
                            }
                        })
                    })
                    .collect();
                let amp: Vec<Complex64> = idx.iter().map(|&i| get_or_zero(amps, i)).collect();
                for (o, &i) in idx.iter().enumerate() {
                    let mut sum = Complex64::new(0.0, 0.0);
                    for (k, &a) in amp.iter().enumerate() {
                        sum += gate[o][k] * a;
                    }
                    if sum.norm_sqr() > AMPLITUDE_CUTOFF {
                        out.insert(i, sum);
                    }
                }
            }
            out
        }
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn f(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        }
        fn c(&mut self) -> Complex64 {
            Complex64::new(self.f(), self.f())
        }
    }

    fn random_state(rng: &mut Rng, num_qubits: usize, entries: usize) -> AHashMap {
        let mut m = AHashMap::default();
        while m.len() < entries {
            m.insert(rng.next() % (1u64 << num_qubits), rng.c());
        }
        m
    }

    /// A random dense matrix, a random diagonal one, or a permutation.
    fn random_matrix<const N: usize>(rng: &mut Rng, kind: u64) -> [[Complex64; N]; N] {
        let zero = Complex64::new(0.0, 0.0);
        let mut g = [[zero; N]; N];
        match kind % 3 {
            0 => g.iter_mut().flatten().for_each(|x| *x = rng.c()),
            1 => (0..N).for_each(|i| g[i][i] = rng.c()),
            _ => (0..N).for_each(|i| g[(i + 1) % N][i] = Complex64::new(1.0, 0.0)),
        }
        g
    }

    fn assert_same(got: &AHashMap, want: &AHashMap) {
        assert_eq!(got.len(), want.len());
        for (k, v) in want {
            assert_eq!(got.get(k), Some(v), "basis index {k}");
        }
    }

    #[test]
    fn single_qubit_matches_reference() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for case in 0..60 {
            let amps = random_state(&mut rng, 8, 1 + (case % 40));
            let gate: Matrix2x2 = random_matrix(&mut rng, case as u64);
            let q = (rng.next() % 8) as usize;
            let mut got = amps.clone();
            apply_single_qubit_sparse(&gate, q, &mut got, 8).unwrap();
            assert_same(&got, &reference::one(&gate, q, &amps));
        }
    }

    #[test]
    fn two_qubit_matches_reference() {
        let mut rng = Rng(12345);
        for case in 0..60 {
            let amps = random_state(&mut rng, 8, 1 + (case % 50));
            let gate: [[Complex64; 4]; 4] = random_matrix(&mut rng, case as u64);
            let q1 = (rng.next() % 8) as usize;
            let q2 = (q1 + 1 + (rng.next() % 7) as usize) % 8;
            let mut got = amps.clone();
            apply_two_qubit_sparse(&gate, q1, q2, &mut got, 8).unwrap();
            assert_same(&got, &reference::multi(&gate, &[1 << q1, 1 << q2], &amps));
        }
    }

    #[test]
    fn three_qubit_matches_reference() {
        let mut rng = Rng(777);
        for case in 0..60 {
            let amps = random_state(&mut rng, 8, 1 + (case % 60));
            let gate: [[Complex64; 8]; 8] = random_matrix(&mut rng, case as u64);
            let mut qs = [0usize; 3];
            qs[0] = (rng.next() % 8) as usize;
            qs[1] = (qs[0] + 1 + (rng.next() % 7) as usize) % 8;
            qs[2] = (0..8).find(|q| !qs[..2].contains(q)).unwrap();
            let mut got = amps.clone();
            apply_three_qubit_sparse(&gate, qs[0], qs[1], qs[2], &mut got, 8).unwrap();
            let masks = [1 << qs[0], 1 << qs[1], 1 << qs[2]];
            assert_same(&got, &reference::multi(&gate, &masks, &amps));
        }
    }

    #[test]
    fn diagonal_gate_drops_amplitudes_that_reach_zero() {
        let mut amps = AHashMap::default();
        amps.insert(0b0, Complex64::new(1.0, 0.0));
        amps.insert(0b1, Complex64::new(0.5, 0.0));
        let gate = [
            [Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)],
            [Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0)],
        ];
        apply_single_qubit_sparse(&gate, 0, &mut amps, 1).unwrap();
        assert_eq!(amps.len(), 1);
        assert_eq!(amps[&0], Complex64::new(1.0, 0.0));
    }
}
