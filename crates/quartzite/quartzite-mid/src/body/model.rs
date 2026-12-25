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

// ---------------------------------------------------------------------------------------------
// The std helpers of lithos 14.5.4 and 4.12 over `fixed<i16, frac: 11>` quantities (raw value = the
// quantity times 2048), built from the kernels above. Products widen to 64 bits here; the tests
// assert every intermediate of the in-range inputs also fits the 32-bit body.

/// `rot2.wind(k)`: the exact `k`-fold cover, one multiply in `wrapping u16` (14.3, B14.4).
pub fn wind(theta: u16, k: u16) -> u16 {
    theta.wrapping_mul(k)
}

/// `1 / sqrt(3)` in Q15.
const INV_SQRT3_Q15: i64 = 18_919;
/// `sqrt(3) / 2` in Q15.
const HALF_SQRT3_Q15: i64 = 28_378;
/// `1 / 24` in Q15 (`v_bus_nom` of the slice: 24 V).
const INV_VBUS_Q15: i64 = 1_365;

/// Amplitude-invariant Clarke at `theta`, then Park: `(d, q)` of the phase currents `ia`, `ib`.
/// Every term is the lithos 14.5.4 formula; the error against the real-number result is the two
/// Q15 products, a few LSB of Q11 (the vectors test states it).
pub fn clarke_park(ia: i64, ib: i64, theta: u16) -> (i64, i64) {
    let (s, c) = (sin_q15(theta), cos_q15(theta));
    let alpha = ia;
    let beta = round_shift64((ia + 2 * ib) * INV_SQRT3_Q15, 15);
    (
        round_shift64(alpha * c + beta * s, 15),
        round_shift64(beta * c - alpha * s, 15),
    )
}

/// Inverse Park: `(alpha, beta)` of the rotating-frame voltages `vd`, `vq` at `theta`.
pub fn inv_park(vd: i64, vq: i64, theta: u16) -> (i64, i64) {
    let (s, c) = (sin_q15(theta), cos_q15(theta));
    (
        round_shift64(vd * c - vq * s, 15),
        round_shift64(vd * s + vq * c, 15),
    )
}

/// Space-vector modulation by min-max zero-sequence injection, no clamp: the three duties in Q15
/// from `alpha`, `beta` in Q11 volts, over the 24 V nominal bus.
pub fn svm(alpha: i64, beta: i64) -> [i64; 3] {
    let half_beta = round_shift64(HALF_SQRT3_Q15 * beta, 15);
    let half_alpha = alpha >> 1;
    let u = [alpha, half_beta - half_alpha, -half_beta - half_alpha];
    let hi = u.iter().copied().max().unwrap_or(0);
    let lo = u.iter().copied().min().unwrap_or(0);
    let u0 = -((hi + lo) >> 1);
    // duty = 1/2 + (u + u0) / 24 V; Q11 volts times Q15 per volt is Q26, to Q15
    u.map(|x| 16384 + round_shift64((x + u0) * INV_VBUS_Q15, 11))
}

fn round_shift64(v: i64, n: u32) -> i64 {
    (v + (1 << (n - 1))) >> n
}

/// The anti-windup kind of a `PidCfg` (4.12): `kb_ts` is `kb * ts` in Q15.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aw {
    /// The integrator is bounded to `limits`.
    Clamp,
    /// Back-calculation with `kb * ts`.
    BackCalc(i64),
}

/// A `PidCfg` with its gains folded to the run-line period, each in Q15 (so `1.0` is 32768), and
/// the band in Q11. Only the identity derivative filter is modelled.
#[derive(Debug, Clone, Copy)]
pub struct PidCfg {
    /// `kp`.
    pub kp: i64,
    /// `ki * ts`.
    pub ki_ts: i64,
    /// `kd / ts`.
    pub kd_over_ts: i64,
    /// The anti-windup kind.
    pub aw: Aw,
    /// `limits.lo`.
    pub lo: i64,
    /// `limits.hi`.
    pub hi: i64,
    /// `setpoint_weight.b` in Q15 (32768 is the default).
    pub b: i64,
    /// `setpoint_weight.c` in Q15 (32768 is the default).
    pub c: i64,
}

/// A `PidState`: the integrator, the previous derivative error and whether a step has run since
/// `init` (the first step takes `e_d_prev = e_d`, no derivative kick).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PidState {
    /// The integrator, Q11.
    pub i: i64,
    /// The previous derivative error, Q11.
    pub e_d_prev: i64,
    /// Set after the first step.
    pub primed: bool,
}

/// The face of a `Saturating` output.
#[derive(Debug, Clone, Copy, Default)]
pub struct SatFace {
    /// Clamped at the top.
    pub saturated_pos: bool,
    /// Clamped at the bottom.
    pub saturated_neg: bool,
}

/// One `pid` step (lithos 4.12), in the spec's order: `e` is `r - y` in Q11; `r` is the reference
/// and only read when the setpoint weights are not the default.
#[allow(clippy::many_single_char_names)] // the prelude's own letters
pub fn pid_step(cfg: &PidCfg, st: &mut PidState, e: i64, sat: SatFace, r: i64) -> i64 {
    const ONE: i64 = 32768;
    let (e_p, e_d) = if cfg.b == ONE && cfg.c == ONE {
        (e, e)
    } else {
        let y = r - e;
        (
            round_shift64(cfg.b * r, 15) - y,
            round_shift64(cfg.c * r, 15) - y,
        )
    };
    let p = round_shift64(cfg.kp * e_p, 15);
    let prev = if st.primed { st.e_d_prev } else { e_d };
    let d = round_shift64(cfg.kd_over_ts * (e_d - prev), 15);
    let u_raw = p + st.i + d;
    let u = u_raw.clamp(cfg.lo, cfg.hi);
    let mut di = round_shift64(cfg.ki_ts * e, 15);
    if let Aw::BackCalc(kb_ts) = cfg.aw {
        di += round_shift64(kb_ts * (u - u_raw), 15);
    }
    // the hold (4.12 step 7, N14-L445): a reported clamp stops `i` in that direction only, and
    // the face carries no magnitude; with both set, only when `di * st.i >= 0` (N14-L601, the
    // sign of `st.i` before the update)
    let both = sat.saturated_pos && sat.saturated_neg;
    let hold = if both {
        di.signum() * st.i.signum() >= 0
    } else {
        (sat.saturated_pos && di > 0) || (sat.saturated_neg && di < 0)
    };
    if hold {
        di = 0;
    }
    st.i = match cfg.aw {
        Aw::Clamp => (st.i + di).clamp(cfg.lo, cfg.hi),
        Aw::BackCalc(_) => st.i + di,
    };
    st.e_d_prev = e_d;
    st.primed = true;
    u
}
