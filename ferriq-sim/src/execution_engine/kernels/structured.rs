//! Gate matrices with zero or identity entries, applied without the work
//! those entries would cost.
//!
//! Many two- and three-qubit gates are mostly zeros: controlled gates,
//! permutations (CNOT-like, Toffoli, Fredkin) and diagonal gates (CZ, CP,
//! RZZ, CCZ). A dense matrix-vector product spends N multiplies per output
//! amplitude on them anyway, and rewrites amplitudes that the gate leaves
//! as they are. [`SparseRows`] keeps only the nonzero terms of each row and
//! marks rows that are a plain 1 on the diagonal, so a kernel reads and
//! writes only the amplitudes the gate changes.
//!
//! The nonzero terms are summed in the same column order as the dense
//! product, so the results are the same up to the sign of zero.

use num_complex::Complex64;

/// The nonzero terms of an `N x N` gate matrix, row by row.
pub(crate) struct SparseRows<const N: usize> {
    /// `(input index, coefficient)` for each nonzero entry of a row.
    terms: [[(usize, Complex64); N]; N],
    /// Number of used entries in `terms[row]`.
    len: [usize; N],
    /// Rows the kernel must write (rows that are not exactly `e_row`).
    rows: [usize; N],
    num_rows: usize,
    /// Inputs read by the rows that are written.
    inputs: [usize; N],
    num_inputs: usize,
}

impl<const N: usize> SparseRows<N> {
    /// `None` when every entry is nonzero: the dense kernel is faster then.
    pub(crate) fn new(gate: &[[Complex64; N]; N]) -> Option<Self> {
        let zero = Complex64::new(0.0, 0.0);
        let one = Complex64::new(1.0, 0.0);
        if gate.iter().flatten().all(|&g| g != zero) {
            return None;
        }

        let mut s = Self {
            terms: [[(0, zero); N]; N],
            len: [0; N],
            rows: [0; N],
            num_rows: 0,
            inputs: [0; N],
            num_inputs: 0,
        };
        let mut used = [false; N];
        for (r, row) in gate.iter().enumerate() {
            for (c, &g) in row.iter().enumerate() {
                if g != zero {
                    s.terms[r][s.len[r]] = (c, g);
                    s.len[r] += 1;
                }
            }
            let unchanged = s.len[r] == 1 && s.terms[r][0] == (r, one);
            if !unchanged {
                s.rows[s.num_rows] = r;
                s.num_rows += 1;
                for &(c, _) in &s.terms[r][..s.len[r]] {
                    used[c] = true;
                }
            }
        }
        for (c, &u) in used.iter().enumerate() {
            if u {
                s.inputs[s.num_inputs] = c;
                s.num_inputs += 1;
            }
        }
        Some(s)
    }

    /// Apply the gate to the amplitudes at `idx` (in local basis order).
    ///
    /// # Safety
    ///
    /// Every `idx[k]` must be in bounds for `state`, and no other thread may
    /// access those indices during the call.
    #[inline]
    pub(crate) unsafe fn apply(&self, state: *mut Complex64, idx: &[usize; N]) {
        // Read every input first: the writes below are in place.
        let mut a = [Complex64::new(0.0, 0.0); N];
        for &c in &self.inputs[..self.num_inputs] {
            a[c] = *state.add(idx[c]);
        }
        for &r in &self.rows[..self.num_rows] {
            let terms = &self.terms[r][..self.len[r]];
            let mut sum = Complex64::new(0.0, 0.0);
            for &(c, g) in terms {
                sum += g * a[c];
            }
            *state.add(idx[r]) = sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fully_dense_matrix_has_no_sparse_form() {
        let g = [[Complex64::new(0.5, 0.0); 2]; 2];
        assert!(SparseRows::new(&g).is_none());
    }

    #[test]
    fn identity_rows_are_skipped_and_their_inputs_not_read() {
        let z = Complex64::new(0.0, 0.0);
        let o = Complex64::new(1.0, 0.0);
        // CP(theta): only |11> changes, and only |11> is read.
        let p = Complex64::from_polar(1.0, 0.25);
        let g = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, p]];
        let s = SparseRows::new(&g).unwrap();
        assert_eq!(&s.rows[..s.num_rows], &[3]);
        assert_eq!(&s.inputs[..s.num_inputs], &[3]);

        let mut state = [Complex64::new(1.0, 2.0); 4];
        unsafe { s.apply(state.as_mut_ptr(), &[0, 1, 2, 3]) };
        assert_eq!(state[0], Complex64::new(1.0, 2.0));
        assert_eq!(state[3], p * Complex64::new(1.0, 2.0));
    }

    #[test]
    fn permutation_reads_all_inputs_before_writing() {
        let z = Complex64::new(0.0, 0.0);
        let o = Complex64::new(1.0, 0.0);
        // Swap of the last two basis states: rows 2 and 3 read each other.
        let g = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
        let s = SparseRows::new(&g).unwrap();
        let mut state = [0.0, 1.0, 2.0, 3.0].map(|x| Complex64::new(x, 0.0));
        unsafe { s.apply(state.as_mut_ptr(), &[0, 1, 2, 3]) };
        assert_eq!(state.map(|c| c.re), [0.0, 1.0, 3.0, 2.0]);
    }
}
