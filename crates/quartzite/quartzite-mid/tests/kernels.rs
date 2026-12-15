#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
//! The numeric kernels of a task body (lithos 14.5.4): the error bounds of the integer `sin`,
//! `cos` and `sqrt` against the exact functions, over the whole input range.

use quartzite_mid::body::model::{cos_q15, isqrt, sin_q15};

/// The largest distance, in Q15 LSB, of `got` from `exact` over every `rot2<u16>` angle.
fn worst(got: fn(u16) -> i64, exact: fn(f64) -> f64) -> f64 {
    (0..=u16::MAX)
        .map(|t| {
            let x = f64::from(t) * std::f64::consts::TAU / 65536.0;
            (got(t) as f64 - exact(x) * 32768.0).abs()
        })
        .fold(0.0, f64::max)
}

#[test]
fn sin_and_cos_are_within_two_lsb_over_every_angle() {
    let (s, c) = (worst(sin_q15, f64::sin), worst(cos_q15, f64::cos));
    assert!(s <= 2.0, "sin: {s} LSB");
    assert!(c <= 2.0, "cos: {c} LSB");
}

#[test]
fn sin_and_cos_hit_the_quadrant_points_exactly() {
    for (t, s, c) in [
        (0u16, 0, 32768),
        (16384, 32768, 0),
        (32768, 0, -32768),
        (49152, -32768, 0),
    ] {
        assert_eq!((sin_q15(t), cos_q15(t)), (s, c), "angle {t}");
    }
    // the symmetry the kernel folds on
    for t in 0..=u16::MAX {
        assert_eq!(sin_q15(t.wrapping_add(32768)), -sin_q15(t));
        assert_eq!(sin_q15(32768u16.wrapping_sub(t)), sin_q15(t));
    }
}

#[test]
fn isqrt_is_the_floor_over_the_32_bit_range() {
    for v in (0..=u32::MAX)
        .step_by(65_537)
        .chain([u32::MAX, u32::MAX - 1, 1 << 31])
    {
        let r = u64::from(isqrt(v));
        let v = u64::from(v);
        assert!(r * r <= v && v < (r + 1) * (r + 1), "isqrt({v}) = {r}");
    }
    for v in 0..70_000u32 {
        let r = u64::from(isqrt(v));
        assert!(r * r <= u64::from(v) && u64::from(v) < (r + 1) * (r + 1));
    }
}
