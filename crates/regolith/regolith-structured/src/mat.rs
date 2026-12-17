//! A dense row-major matrix (the unit-free base of IC-STRUCT `Mat<T>`).

use std::fmt;

/// Why a matrix could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatError {
    /// A dimension is zero.
    ZeroDimension,
    /// `data.len() != rows * cols`.
    EntryCount,
}

impl fmt::Display for MatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MatError::ZeroDimension => "matrix dimension is zero",
            MatError::EntryCount => "matrix entry count",
        })
    }
}

impl std::error::Error for MatError {}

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
    /// `MatError` when a dimension is zero or `data.len() != rows * cols`.
    pub fn new(rows: usize, cols: usize, data: Vec<T>) -> Result<Mat<T>, MatError> {
        if rows == 0 || cols == 0 {
            return Err(MatError::ZeroDimension);
        }
        if rows.checked_mul(cols) != Some(data.len()) {
            return Err(MatError::EntryCount);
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

    /// A matrix whose entry `(r, c)` is `f(r, c)`, called in row-major order.
    pub fn from_fn(n: usize, m: usize, mut f: impl FnMut(usize, usize) -> T) -> Mat<T> {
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

    /// Every entry mapped by `f`, same shape.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Mat<U> {
        Mat {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(f).collect(),
        }
    }
}
