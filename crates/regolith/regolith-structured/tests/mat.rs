//! `Mat<T>` shape rules (moved down from regolith-profile; fail closed on a bad shape).

use regolith_structured::{Mat, MatError};

#[test]
fn rejects_zero_dimension_and_wrong_entry_count() {
    assert_eq!(
        Mat::new(0, 2, Vec::<u8>::new()).unwrap_err(),
        MatError::ZeroDimension
    );
    assert_eq!(
        Mat::new(2, 0, Vec::<u8>::new()).unwrap_err(),
        MatError::ZeroDimension
    );
    assert_eq!(
        Mat::new(2, 2, vec![0u8; 3]).unwrap_err(),
        MatError::EntryCount
    );
}

#[test]
fn row_major_get_and_map() {
    let m = Mat::new(2, 3, vec![1, 2, 3, 4, 5, 6]).unwrap();
    assert_eq!((m.rows(), m.cols()), (2, 3));
    assert_eq!(*m.get(1, 0), 4);
    assert_eq!(m.entries(), &[1, 2, 3, 4, 5, 6]);
    assert_eq!(m.map(|x| x * 2).entries(), &[2, 4, 6, 8, 10, 12]);
}

#[test]
fn from_fn_fills_row_major() {
    let f = Mat::from_fn(2, 2, |r, c| r * 10 + c);
    assert_eq!(f.entries(), &[0, 1, 10, 11]);
}

#[test]
#[should_panic(expected = "index outside the matrix")]
fn get_outside_panics() {
    let m = Mat::new(1, 1, vec![0u8]).unwrap();
    let _v = *m.get(1, 0);
}
