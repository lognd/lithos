//! Reference models of the integer kernels `sqrt`, `sin` and `cos` (lithos 14.5.4, decision D9).
//!
//! Each function is the same integer algorithm the body lowers to LIR, step for step, so the
//! tests can check the compiled kernel against it value for value and the model against the exact
//! function across the whole input range. The stated bounds:
//!
//! - `sin_q15` and `cos_q15`: Q15 results, at most 2 LSB (2^-14) from the exact `sin` and `cos`
//!   of `2 pi theta / 65536` for every one of the 65536 angles.
//! - `isqrt`: `floor(sqrt(v))`, error in `[0, 1)`; `sqrt` of a fixed value at scale `f` is read at
//!   the result scale `g` as `floor(sqrt(m * 2^(2g-f)))`, an error in `[0, 2^-g)`.

/// A quarter turn of a `rot2<u16>` angle.
pub const QUARTER_TURN: i64 = 0x4000;

/// The odd sine polynomial `x (c1 + u2 (c3 + u2 (c5 + u2 c7)))` of the quarter wave, `u2 = x^2` in
/// Q14, coefficients in Q16 (a least squares fit of `sin(pi/2 u)` on 0..=1).
pub const SIN_COEFF: [i64; 4] = [102_943, -42_330, 5_207, -284];

/// `(v + 2^(n-1)) >> n`, arithmetic.
fn round_shift(v: i64, n: u32) -> i64 {
    (v + (1 << (n - 1))) >> n
}

/// `sin` of a `rot2<u16>` angle, 65536 to the turn, in Q15.
pub fn sin_q15(theta: u16) -> i64 {
    let theta = i64::from(theta);
    let low = theta & 0x3FFF;
    let x = if (theta >> 14) & 1 != 0 {
        QUARTER_TURN - low
    } else {
        low
    };
    let u2 = round_shift(x * x, 14);
    let mut t = SIN_COEFF[3];
    for c in SIN_COEFF[..3].iter().rev() {
        t = c + round_shift(u2 * t, 14);
    }
    let r = round_shift(x * t, 15);
    if theta >> 15 != 0 { -r } else { r }
}

/// `cos` of a `rot2<u16>` angle in Q15: the sine a quarter turn on.
pub fn cos_q15(theta: u16) -> i64 {
    sin_q15(theta.wrapping_add(0x4000))
}

/// `floor(sqrt(v))` of an unsigned 32-bit value, by the digit-by-digit method the body unrolls.
pub fn isqrt(v: u32) -> u32 {
    let (mut x, mut res) = (u64::from(v), 0u64);
    for step in 0..16 {
        let bit = 1u64 << (30 - 2 * step);
        let t = res + bit;
        if t <= x {
            x -= t;
            res = (res >> 1) + bit;
        } else {
            res >>= 1;
        }
    }
    u32::try_from(res).unwrap_or(0)
}
