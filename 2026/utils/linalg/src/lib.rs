use std::{fmt::Display, iter::repeat_n};

use num_traits::{Num, NumOps, Signed};

/// A matrix primarily to be used for linear algebra problems
pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    storage: Vec<Vec<T>>,
}

impl<T: Display + NumOps> Display for Matrix<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let max_width = self
            .storage
            .iter()
            .flatten()
            .map(|v| v.to_string().len())
            .max()
            .unwrap_or(0)
            + 1;
        for row in &self.storage {
            for col in row {
                write!(f, "{col:max_width$}")?;
            }
            writeln!(f)?;
        }
        writeln!(f)
    }
}

impl<T: Default + Clone + Copy + Num> Matrix<T> {
    pub fn new(rows: usize, cols: usize) -> Self {
        let storage = Vec::from_iter((0..rows).map(|_| repeat_n(T::default(), cols).collect()));
        Self { rows, cols, storage }
    }
    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }
    pub fn set(&mut self, row: usize, col: usize, value: T) {
        self.storage[row][col] = value
    }
    pub fn set_row(&mut self, row: usize, values: &[T]) {
        assert_eq!(values.len(), self.cols);
        self.storage[row].copy_from_slice(values);
    }
    pub fn get(&self, row: usize, col: usize) -> &T {
        &self.storage[row][col]
    }
    pub fn get_mut(&mut self, row: usize, col: usize) -> &mut T {
        &mut self.storage[row][col]
    }
    pub fn swap_rows(&mut self, a: usize, b: usize) {
        self.storage.swap(a, b);
    }
    pub fn row_add(&mut self, row: usize, value: T) {
        for val in self.storage[row].iter_mut() {
            *val = *val + value
        }
    }
    pub fn row_mul(&mut self, row: usize, value: T) {
        for val in self.storage[row].iter_mut() {
            *val = *val * value
        }
    }
    pub fn row_div(&mut self, row: usize, value: T) {
        for val in self.storage[row].iter_mut() {
            *val = *val / value
        }
    }

    /// Transform the matrix into reduced row echelon form (RREF). Delays division to avoid
    /// floating point where possible, so should work with integer types when the answers are nice.
    ///   Assumes: the matrix is augmented (the last column is equals)
    ///   Returns: the result of each equation or None if free
    pub fn gaussian_elimination(&mut self) -> Vec<Option<T>> {
        let mut pivot_row = 0;
        let mut pivot_col = 0;
        let mut pivots = Vec::new();
        let num_vars = self.cols() - 1;

        while pivot_row < self.rows() && pivot_col < num_vars {
            if self.get(pivot_row, pivot_col).is_zero() {
                for row in pivot_row + 1..self.rows() {
                    if !self.get(row, pivot_col).is_zero() {
                        self.swap_rows(row, pivot_row);
                        break;
                    }
                }
            }

            if self.get(pivot_row, pivot_col).is_zero() {
                pivot_col += 1;
                continue;
            }
            pivots.push((pivot_row, pivot_col));

            let p = *self.get(pivot_row, pivot_col);
            for row in 0..self.rows() {
                if row == pivot_row {
                    continue;
                }
                let t = *self.get(row, pivot_col);
                if !t.is_zero() {
                    for col in 0..self.cols() {
                        let cell_value = *self.get(row, col);
                        let pivot_val = *self.get(pivot_row, col);
                        self.set(row, col, p * cell_value - t * pivot_val);
                    }
                }
            }

            pivot_row += 1;
            pivot_col += 1;
        }

        // Divide each row by its pivot to normalize
        for (r, c) in &pivots {
            let p = *self.get(*r, *c);
            self.row_div(*r, p);
        }

        let mut results = vec![None; num_vars];

        for (r, c) in &pivots {
            // Only consider variable columns (ignore a pivot in the augmented equals column, if any)
            if *c >= num_vars {
                continue;
            }

            // Check that no other variable column in row `r` is non-zero (meaning no dependency on a free variable)
            let is_unique = (0..num_vars).all(|col| col == *c || self.get(*r, col).is_zero());

            if is_unique {
                results[*c] = Some(*self.get(*r, num_vars));
            }
        }

        results
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use super::*;
    use num::Complex;
    use rstest::rstest;

    #[rstest]
    fn display() {
        let mut mat = Matrix::new(3, 3);
        mat.set(0, 0, 1);
        mat.set(1, 1, 2);
        mat.set(2, 2, 3);
        let mut buf = Cursor::new([0u8; 21]);
        write!(buf, "{mat}");
        assert_eq!(b" 1 0 0\n 0 2 0\n 0 0 3\n", buf.get_ref());
    }

    #[rstest]
    fn elimination() {
        let mut mat = Matrix::new(3, 3);
        mat.set_row(0, &[0, 2, 4]);
        mat.set_row(1, &[3, 6, 9]);
        mat.set_row(2, &[1, 5, 2]);
        mat.gaussian_elimination();
        assert_eq!(&mat.storage, &[[1, 2, 3], [0, 1, 2], [0, 0, 1]])
    }
}
