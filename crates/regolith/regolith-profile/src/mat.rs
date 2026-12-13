//! A dense row-major matrix (IC-STRUCT has no matrix type yet; this one carries no units).

use crate::ProfileError;

/// A dense `rows x cols` matrix, row-major, at least one entry.
#[derive(Clone, Debug)]
pub struct Mat<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T> Mat<T> {
    /// A matrix from its entries in row-major order.
    ///
    /// # Errors
    /// `ProfileError::TableShape` when a dimension is zero or `data.len() != rows * cols`.
    pub fn new(rows: usize, cols: usize, data: Vec<T>) -> Result<Mat<T>, ProfileError> {
        if rows == 0 || cols == 0 {
            return Err(ProfileError::TableShape("matrix dimension is zero"));
        }
        if rows.checked_mul(cols) != Some(data.len()) {
            return Err(ProfileError::TableShape("matrix entry count"));
        }
        Ok(Mat { rows, cols, data })
    }

    /// Row count.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Column count.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Entry `(r, c)`.
    ///
    /// # Panics
    /// When `(r, c)` is outside the matrix.
    pub fn get(&self, r: usize, c: usize) -> &T {
        assert!(r < self.rows && c < self.cols, "index outside the matrix");
        &self.data[r * self.cols + c]
    }

    /// The entries in row-major order.
    pub fn entries(&self) -> &[T] {
        &self.data
    }

    pub(crate) fn from_fn(n: usize, m: usize, mut f: impl FnMut(usize, usize) -> T) -> Mat<T> {
        let mut data = Vec::with_capacity(n * m);
        for r in 0..n {
            for c in 0..m {
                data.push(f(r, c));
            }
        }
        Mat {
            rows: n,
            cols: m,
            data,
        }
    }

    pub(crate) fn map<U>(&self, f: impl FnMut(&T) -> U) -> Mat<U> {
        Mat {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(f).collect(),
        }
    }
}
