//! Exact helpers and the elementary enclosures the affine forms need (lithos 4.7).
//!
//! Every enclosure here is outward: the true value lies in `lo..=hi`. The pairs are tight to
//! about `BITS` bits but are not the profile's correctly rounded adjacent dyadic pair.

use regolith_num::{Exact, round_outward};

/// Working precision of an enclosure (mantissa bits).
pub(crate) const BITS: u32 = 96;
/// `affine_slope_bits` (lithos 4.7): mantissa bits of a min-range slope.
pub(crate) const SLOPE_BITS: u32 = 64;
/// Mantissa bits of an informative derivative slot (sensitivity pass; never a bound).
pub(crate) const DERIV_BITS: u32 = 64;

pub(crate) fn int(v: i64) -> Exact {
    Exact::from_int(v)
}

pub(crate) fn mul(a: &Exact, b: &Exact) -> Exact {
    a.checked_mul(b).expect("pi power within i16")
}

pub(crate) fn div(a: &Exact, b: &Exact) -> Exact {
    a.checked_div(b)
        .expect("non-zero divisor, pi power within i16")
}

pub(crate) fn half(a: &Exact) -> Exact {
    div(a, &int(2))
}

pub(crate) fn abs(a: &Exact) -> Exact {
    if a.signum() < 0 {
        -a.clone()
    } else {
        a.clone()
    }
}

pub(crate) fn pow2(e: u32) -> Exact {
    int(2)
        .checked_pow_ratio(i32::try_from(e).expect("small exponent"), 1)
        .expect("2^e")
}

/// Rational enclosure `(lo, hi)` of any `Exact` (a point when it has no pi power).
pub(crate) fn enc(x: &Exact) -> (Exact, Exact) {
    if x.pi_pow() == 0 {
        (x.clone(), x.clone())
    } else {
        let i = round_outward(x, BITS);
        (i.lo().to_exact(), i.hi().to_exact())
    }
}

/// A rational `>= x`.
pub(crate) fn hi(x: &Exact) -> Exact {
    enc(x).1
}

/// A rational `<= x`.
pub(crate) fn lo(x: &Exact) -> Exact {
    enc(x).0
}

/// A dyadic `<= x` with about `BITS` bits.
pub(crate) fn down(x: &Exact) -> Exact {
    round_outward(x, BITS).lo().to_exact()
}

/// A dyadic `>= x` with about `BITS` bits.
pub(crate) fn up(x: &Exact) -> Exact {
    round_outward(x, BITS).hi().to_exact()
}

/// `a + b` as a value plus a non-negative error radius: exact (radius 0) unless the pi powers
/// differ, then the midpoint of the rational enclosure and its radius.
pub(crate) fn add_err(a: &Exact, b: &Exact) -> (Exact, Exact) {
    if let Ok(s) = a.checked_add(b) {
        return (s, Exact::zero());
    }
    let (al, ah) = enc(a);
    let (bl, bh) = enc(b);
    let l = radd(&al, &bl);
    let h = radd(&ah, &bh);
    (half(&radd(&l, &h)), half(&rsub(&h, &l)))
}

/// Sum of two rationals (or equal pi powers).
pub(crate) fn radd(a: &Exact, b: &Exact) -> Exact {
    a.checked_add(b).expect("rational sum")
}

pub(crate) fn rsub(a: &Exact, b: &Exact) -> Exact {
    a.checked_sub(b).expect("rational difference")
}

/// Upper bound of `a + b` for any pi powers.
pub(crate) fn add_hi(a: &Exact, b: &Exact) -> Exact {
    a.checked_add(b).unwrap_or_else(|_| radd(&hi(a), &hi(b)))
}

/// Lower bound of `a + b` for any pi powers.
pub(crate) fn add_lo(a: &Exact, b: &Exact) -> Exact {
    a.checked_add(b).unwrap_or_else(|_| radd(&lo(a), &lo(b)))
}

/// Midpoint and radius of `lo..=hi` (rationals).
pub(crate) fn mid_rad(l: &Exact, h: &Exact) -> (Exact, Exact) {
    (half(&radd(l, h)), half(&rsub(h, l)))
}

/// Round toward zero to `bits` mantissa bits.
pub(crate) fn round_toward_zero(v: &Exact, bits: u32) -> Exact {
    if v.is_zero() {
        return Exact::zero();
    }
    let pick = |b: u32| {
        let i = round_outward(v, b);
        if v.signum() > 0 {
            i.lo().clone()
        } else {
            i.hi().clone()
        }
    };
    let r = pick(bits);
    if r.mantissa_bits() > u64::from(bits) {
        pick(bits - 1).to_exact()
    } else {
        r.to_exact()
    }
}

/// A short dyadic near `v` (informative values only).
pub(crate) fn approx(v: &Exact) -> Exact {
    if v.is_zero() {
        return Exact::zero();
    }
    round_outward(v, DERIV_BITS).lo().to_exact()
}

/// `2^e` for a signed exponent.
pub(crate) fn pow2_signed(e: i64) -> Exact {
    let p = i32::try_from(e).expect("exponent within i32");
    int(2).checked_pow_ratio(p, 1).expect("2^e")
}

/// An `e` with `x <= 2^e`, within a few bits, `x > 0`.
pub(crate) fn log2_ceil(x: &Exact) -> i64 {
    let d = round_outward(x, 1);
    let h = d.hi();
    i64::from(h.exponent()) + i64::try_from(h.mantissa_bits()).expect("bits")
}

// ---- sqrt ----

/// Enclosure of `sqrt(x)`, `x >= 0`; a point when the root is exact.
pub(crate) fn sqrt_enc(x: &Exact) -> (Exact, Exact) {
    if let Ok(r) = x.checked_pow_ratio(1, 2) {
        return (r.clone(), r);
    }
    if x.pi_pow() != 0 {
        let (l, h) = enc(x);
        let l = if l.signum() < 0 { Exact::zero() } else { l };
        return (sqrt_enc(&l).0, sqrt_enc(&h).1);
    }
    // start at 2^ceil(e/2) >= sqrt(x), with x <= 2^e
    let e = log2_ceil(x);
    let mut y = pow2_signed(e.div_euclid(2) + e.rem_euclid(2));
    let tol_den = pow2(BITS - 8);
    for _ in 0..20_000 {
        let q = div(x, &y);
        let gap = rsub(&y, &q);
        if gap <= div(&y, &tol_den) {
            break;
        }
        y = up(&half(&radd(&y, &q)));
    }
    // y >= sqrt(x) (AM-GM, rounded up), so x / y <= sqrt(x).
    (down(&div(x, &y)), y)
}

// ---- exp ----

/// Whether `|x| <= 2^10`, the largest exponential argument enclosed (bounds the sizes).
pub(crate) fn exp_arg_ok(x: &Exact) -> bool {
    hi(&abs(x)) <= int(1 << 10)
}

/// Enclosure of `exp(x)` for `|x| <= 2^10`.
pub(crate) fn exp_enc(x: &Exact) -> (Exact, Exact) {
    if x.is_zero() {
        return (Exact::one(), Exact::one());
    }
    let (l, h) = enc(x);
    let (l, h) = (down(&l), up(&h));
    (exp_dyadic(&l).0, exp_dyadic(&h).1)
}

fn exp_dyadic(x: &Exact) -> (Exact, Exact) {
    let quarter_half = Exact::ratio(1, 2).expect("1/2");
    let mut y = x.clone();
    let mut m = 0u32;
    while abs(&y) > quarter_half {
        y = half(&y);
        m += 1;
    }
    // Taylor sum with rounded terms; rho tracks rounding, |y|/n <= 1/2 keeps it bounded by 2*rho.
    let mut t = Exact::one();
    let mut s = Exact::one();
    let mut rho = Exact::zero();
    let tiny = div(&Exact::one(), &pow2(BITS + 16));
    let mut n = 1i64;
    loop {
        let exact = div(&mul(&t, &y), &int(n));
        let r = down(&exact);
        rho = radd(&rho, &abs(&rsub(&exact, &r)));
        t = r;
        s = radd(&s, &t);
        if abs(&t) < tiny && n >= 2 {
            break;
        }
        n += 1;
    }
    // tail <= |t_n|, rounding <= 2 * rho
    let err = radd(&abs(&t), &mul(&int(2), &rho));
    let (mut lo, mut hi) = (down(&rsub(&s, &err)), up(&radd(&s, &err)));
    for _ in 0..m {
        lo = down(&mul(&lo, &lo));
        hi = up(&mul(&hi, &hi));
    }
    (lo, hi)
}

// ---- ln ----

/// Enclosure of `ln(x)`, `x > 0`.
pub(crate) fn ln_enc(x: &Exact) -> (Exact, Exact) {
    if *x == Exact::one() {
        return (Exact::zero(), Exact::zero());
    }
    let (l, h) = enc(x);
    let (l, h) = (down(&l), up(&h));
    (ln_pos(&l).0, ln_pos(&h).1)
}

/// `2 * atanh(z)` for rational `0 <= z <= 1/3`, enclosed.
fn two_atanh(z: &Exact) -> (Exact, Exact) {
    let z2 = mul(z, z);
    let (z2l, z2h) = (down(&z2), up(&z2));
    let (mut pl, mut ph) = (down(z), up(z));
    let (mut sl, mut sh) = (Exact::zero(), Exact::zero());
    let tiny = div(&Exact::one(), &pow2(BITS + 8));
    let mut i = 0i64;
    loop {
        let k = int(2 * i + 1);
        sl = radd(&sl, &down(&div(&pl, &k)));
        sh = radd(&sh, &up(&div(&ph, &k)));
        pl = down(&mul(&pl, &z2l));
        ph = up(&mul(&ph, &z2h));
        i += 1;
        if ph < tiny {
            break;
        }
    }
    // tail <= p_N / ((2N+1)(1 - z^2)) <= (9/8) p_N / (2N+1)
    let tail = up(&div(
        &mul(&ph, &Exact::ratio(9, 8).expect("9/8")),
        &int(2 * i + 1),
    ));
    sh = radd(&sh, &tail);
    (mul(&int(2), &sl), mul(&int(2), &sh))
}

fn ln_pos(x: &Exact) -> (Exact, Exact) {
    static LN2: std::sync::OnceLock<(Exact, Exact)> = std::sync::OnceLock::new();
    let two = int(2);
    let one = Exact::one();
    let mut k = log2_ceil(x) - 1;
    let mut y = div(x, &pow2_signed(k));
    while y >= two {
        y = half(&y);
        k += 1;
    }
    while y < one {
        y = mul(&y, &two);
        k -= 1;
    }
    let z = div(&rsub(&y, &one), &radd(&y, &one));
    let (yl, yh) = two_atanh(&z);
    if k == 0 {
        return (yl, yh);
    }
    let (l2l, l2h) = LN2
        .get_or_init(|| two_atanh(&Exact::ratio(1, 3).expect("1/3")))
        .clone();
    let kk = int(k);
    let (a, b) = (mul(&kk, &l2l), mul(&kk, &l2h));
    let (kl, kh) = if k > 0 { (a, b) } else { (b, a) };
    (radd(&kl, &yl), radd(&kh, &yh))
}

// ---- sin, cos ----

/// Enclosure of `sin` (`odd`) or `cos` at a rational point, `|x| <= 64`.
fn trig_point(x: &Exact, odd: bool) -> (Exact, Exact) {
    if x.is_zero() {
        return if odd {
            (Exact::zero(), Exact::zero())
        } else {
            (Exact::one(), Exact::one())
        };
    }
    let ax = abs(x);
    let tiny = div(&Exact::one(), &pow2(BITS));
    let mut t = Exact::one();
    let mut e = Exact::zero();
    let mut s = Exact::zero();
    let mut err = Exact::zero();
    let mut n = 0i64;
    loop {
        let parity_odd = n % 2 == 1;
        if parity_odd == odd {
            let neg = if odd {
                (n - 1) / 2 % 2 == 1
            } else {
                n / 2 % 2 == 1
            };
            s = if neg { rsub(&s, &t) } else { radd(&s, &t) };
            err = radd(&err, &e);
        }
        if int(n) > mul(&int(2), &ax) && radd(&abs(&t), &e) < tiny {
            break;
        }
        let exact = div(&mul(&t, x), &int(n + 1));
        let r = down(&exact);
        e = radd(
            &up(&div(&mul(&e, &ax), &int(n + 1))),
            &abs(&rsub(&exact, &r)),
        );
        t = r;
        n += 1;
    }
    // remaining tail: terms decrease at least geometrically by 1/2 past n > 2|x|
    let rem = mul(&int(2), &radd(&abs(&t), &e));
    let err = radd(&err, &rem);
    let one = Exact::one();
    let l = down(&rsub(&s, &err)).max(-one.clone());
    let h = up(&radd(&s, &err)).min(one);
    (l, h)
}

/// Range enclosure of `sin` (`odd`) or `cos` over `a..=b` (range form, lithos 4.7).
pub(crate) fn trig_range(a: &Exact, b: &Exact, odd: bool) -> (Exact, Exact) {
    let (al, bh) = (lo(a), hi(b));
    let one = Exact::one();
    let full = (-one.clone(), one.clone());
    let lim = int(64);
    if rsub(&bh, &al) >= int(7) || abs(&al) > lim || abs(&bh) > lim {
        return full;
    }
    let (l1, h1) = trig_point(&al, odd);
    let (l2, h2) = trig_point(&bh, odd);
    let (mut l, mut h) = (l1.min(l2), h1.max(h2));
    let (pl, ph) = pi_enc();
    for j in -22i64..=22 {
        // extremum at (j + 1/2) pi for sin, j pi for cos; value (-1)^j
        let c = if odd {
            Exact::ratio(2 * j + 1, 2).expect("half-integer")
        } else {
            int(j)
        };
        let (x1, x2) = (mul(&c, &pl), mul(&c, &ph));
        let (cl, ch) = (x1.clone().min(x2.clone()), x1.max(x2));
        if cl <= bh && ch >= al {
            if j.rem_euclid(2) == 0 {
                h = one.clone();
            } else {
                l = -one.clone();
            }
        }
    }
    (l, h)
}

/// The rational enclosure of `pi` at `BITS`, computed once.
fn pi_enc() -> (Exact, Exact) {
    static PI: std::sync::OnceLock<(Exact, Exact)> = std::sync::OnceLock::new();
    PI.get_or_init(|| enc(&Exact::pi(1))).clone()
}

/// `sin` (`odd`) or `cos` at one point (informative derivative slots); `-1..=1` past `|x| > 64`.
pub(crate) fn trig_at(x: &Exact, odd: bool) -> (Exact, Exact) {
    let x = lo(x);
    if abs(&x) > int(64) {
        return (-Exact::one(), Exact::one());
    }
    trig_point(&x, odd)
}

/// `1/2`.
pub(crate) fn one_half() -> Exact {
    Exact::ratio(1, 2).expect("1/2")
}
