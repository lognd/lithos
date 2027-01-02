//! Van Loan matrix exponential (lithos 4.7): containment, squaring count, Pade coefficients,
//! exact cases, endpoint precision.

use regolith_num::{Dyadic, Exact, Interval};
use regolith_profile::{Mat, expm_squarings, expm_van_loan, pade_13_coefficients};

fn i(n: i64) -> Exact {
    Exact::from_int(n)
}

fn dec(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

fn m(rows: usize, cols: usize, v: Vec<Exact>) -> Mat<Exact> {
    Mat::new(rows, cols, v).unwrap()
}

fn encloses(x: &Interval<Dyadic>, lo: &Exact, hi: &Exact) -> bool {
    x.lo().to_exact() <= *lo && *hi <= x.hi().to_exact()
}

fn width(x: &Interval<Dyadic>) -> Exact {
    x.hi().to_exact().checked_sub(&x.lo().to_exact()).unwrap()
}

#[test]
fn pade_13_matches_higham() {
    // Higham 2005, Table 2.3 integer coefficients b_0..b_13 (scaled so b_13 = 1).
    let higham: [i64; 14] = [
        64_764_752_532_480_000,
        32_382_376_266_240_000,
        7_771_770_303_897_600,
        1_187_353_796_428_800,
        129_060_195_264_000,
        10_559_470_521_600,
        670_442_572_800,
        33_522_128_640,
        1_323_241_920,
        40_840_800,
        960_960,
        16_380,
        182,
        1,
    ];
    let b = pade_13_coefficients();
    assert_eq!(b[0], Exact::one());
    let scale = i(higham[0]);
    for (k, h) in higham.iter().enumerate() {
        assert_eq!(b[k].checked_mul(&scale).unwrap(), i(*h), "b_{k}");
    }
}

#[test]
fn squaring_count_follows_theta_13() {
    let one = |x: Exact| m(1, 1, vec![x]);
    assert_eq!(expm_squarings(&one(i(0))), 0);
    assert_eq!(expm_squarings(&one(dec("5.37"))), 0);
    assert_eq!(expm_squarings(&one(dec("5.371"))), 1);
    assert_eq!(expm_squarings(&one(dec("10.74"))), 1);
    assert_eq!(expm_squarings(&one(dec("-10.75"))), 2);
}

#[test]
fn squaring_count_uses_the_largest_column_sum() {
    // norm_1 is the largest column sum: column 0 sums to 6.
    let a = m(2, 2, vec![i(3), i(1), i(-3), i(1)]);
    assert_eq!(expm_squarings(&a), 1);
}

#[test]
fn zero_matrix_is_exact_identity() {
    let r = expm_van_loan(&m(2, 2, vec![i(0), i(0), i(0), i(0)]), 64);
    for (r_, c) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let want = if r_ == c { i(1) } else { i(0) };
        let x = r.get(r_, c);
        assert_eq!(x.lo().to_exact(), want);
        assert_eq!(x.hi().to_exact(), want);
    }
}

#[test]
fn exp_one_encloses_e() {
    let r = expm_van_loan(&m(1, 1, vec![i(1)]), 128);
    let x = r.get(0, 0);
    let e_lo = dec("2.71828182845904523536028747135266249775");
    let e_hi = dec("2.71828182845904523536028747135266249776");
    assert!(encloses(x, &e_lo, &e_hi), "{x:?}");
    assert!(width(x) < dec("1e-20"), "{x:?}");
}

#[test]
fn exp_ten_encloses_with_squaring() {
    let r = expm_van_loan(&m(1, 1, vec![i(10)]), 128);
    let x = r.get(0, 0);
    let lo = dec("22026.4657948067165169579006452842443663");
    let hi = dec("22026.4657948067165169579006452842443664");
    assert!(encloses(x, &lo, &hi), "{x:?}");
    assert!(width(x) < dec("1e-6"), "{x:?}");
}

#[test]
fn exp_minus_three_diag() {
    let r = expm_van_loan(&m(2, 2, vec![i(-3), i(0), i(0), i(1)]), 128);
    let lo = dec("0.0497870683678639429793424156500617766316");
    let hi = dec("0.0497870683678639429793424156500617766317");
    assert!(encloses(r.get(0, 0), &lo, &hi));
    assert!(encloses(r.get(0, 1), &i(0), &i(0)));
}

#[test]
fn nilpotent_is_enclosed() {
    let r = expm_van_loan(&m(2, 2, vec![i(0), i(1), i(0), i(0)]), 64);
    assert!(encloses(r.get(0, 0), &i(1), &i(1)));
    assert!(encloses(r.get(0, 1), &i(1), &i(1)));
    assert!(encloses(r.get(1, 0), &i(0), &i(0)));
    assert!(encloses(r.get(1, 1), &i(1), &i(1)));
}

#[test]
fn rotation_by_pi_is_minus_identity() {
    let pi = Exact::pi(1);
    let r = expm_van_loan(&m(2, 2, vec![i(0), -pi.clone(), pi, i(0)]), 128);
    assert!(encloses(r.get(0, 0), &i(-1), &i(-1)));
    assert!(encloses(r.get(1, 1), &i(-1), &i(-1)));
    assert!(encloses(r.get(0, 1), &i(0), &i(0)));
    assert!(width(r.get(0, 0)) < dec("1e-12"));
}

#[test]
fn endpoints_have_at_most_prec_bits() {
    for prec in [24u32, 53, 64, 100] {
        let r = expm_van_loan(&m(2, 2, vec![i(1), i(2), dec("0.5"), i(-1)]), prec);
        for row in 0..2 {
            for col in 0..2 {
                let x = r.get(row, col);
                assert!(x.lo().mantissa_bits() <= u64::from(prec));
                assert!(x.hi().mantissa_bits() <= u64::from(prec));
            }
        }
    }
}

#[test]
#[should_panic(expected = "square")]
fn non_square_panics() {
    std::hint::black_box(expm_van_loan(&m(1, 2, vec![i(0), i(0)]), 64));
}

#[test]
fn mat_shape_is_checked() {
    assert!(Mat::new(2, 2, vec![i(0); 3]).is_err());
    assert!(Mat::<Exact>::new(0, 0, vec![]).is_err());
}
