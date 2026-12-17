//! The matrix exponential member (lithos 4.7): Van Loan scaling and squaring, Pade order 13,
//! `s = max(0, ceil(log2(norm_1(A) / theta_13)))`, an interval solve preconditioned by the
//! inverse midpoint with `krawczyk_iterations` full Krawczyk steps, and an outward remainder
//! that bounds the Pade truncation error.

use std::sync::OnceLock;

use regolith_num::{Dyadic, Exact, Interval, ceil_bits, floor_bits};

type Iv = Interval<Exact>;

use crate::constants::constants;
use crate::iv::{add, div, mul, pow2, sub};
use regolith_structured::Mat;

/// The diagonal Pade `[13/13]` numerator coefficients of `exp`, normalised `b_0 = 1`:
/// `b_k = (26 - k)! 13! / (26! k! (13 - k)!)`; the denominator is `q_k = (-1)^k b_k`.
///
/// # Panics
/// Never: the factorials are of small integers.
pub fn pade_13_coefficients() -> [Exact; 14] {
    let m = 13i64;
    let fact =
        |n: i64| -> Exact { (1..=n).fold(Exact::one(), |acc, k| mul(&acc, &Exact::from_int(k))) };
    std::array::from_fn(|k| {
        let k = i64::try_from(k).expect("k <= 13");
        let num = mul(&fact(2 * m - k), &fact(m));
        let den = mul(&mul(&fact(2 * m), &fact(k)), &fact(m - k));
        div(&num, &den)
    })
}

/// Upper magnitude bound of an entry: exact for a rational, the outward pi bound otherwise.
fn entry_mag(x: &Exact, w: u32) -> Exact {
    Iv::of(x, w).mag()
}

/// `norm_1` (largest column sum of magnitudes) of an interval matrix.
fn norm_1(m: &Mat<Iv>) -> Exact {
    (0..m.cols())
        .map(|c| (0..m.rows()).fold(Exact::zero(), |acc, r| add(&acc, &m.get(r, c).mag())))
        .max()
        .expect("at least one column")
}

/// The squaring count `s = max(0, ceil(log2(norm_1(A) / theta_13)))`, `norm_1` over the upper
/// magnitude bound of each entry (pi entries bounded at `dyadic_precision_bits`).
pub fn expm_squarings(a: &Mat<Exact>) -> u32 {
    let w = constants().dyadic_precision_bits;
    let norm = norm_1(&a.map(|x| Iv::point(entry_mag(x, w))));
    let mut bound = constants().theta_13.clone();
    let mut s = 0u32;
    while norm > bound {
        bound = mul(&bound, &Exact::from_int(2));
        s += 1;
    }
    s
}

fn identity(n: usize) -> Mat<Iv> {
    Mat::from_fn(n, n, |r, c| {
        Iv::point(if r == c { Exact::one() } else { Exact::zero() })
    })
}

fn matmul(a: &Mat<Iv>, b: &Mat<Iv>, w: u32) -> Mat<Iv> {
    Mat::from_fn(a.rows(), b.cols(), |r, c| {
        (0..a.cols()).fold(Iv::point(Exact::zero()), |acc, k| {
            acc.add_outward(&a.get(r, k).mul_outward(b.get(k, c), w), w)
        })
    })
}

fn zip(a: &Mat<Iv>, b: &Mat<Iv>, f: impl Fn(&Iv, &Iv) -> Iv) -> Mat<Iv> {
    Mat::from_fn(a.rows(), a.cols(), |r, c| f(a.get(r, c), b.get(r, c)))
}

/// Exact inverse of a rational matrix by Gauss-Jordan, first non-zero pivot.
fn inverse(m: &Mat<Exact>) -> Mat<Exact> {
    let n = m.rows();
    let mut a: Vec<Vec<Exact>> = (0..n)
        .map(|r| {
            (0..2 * n)
                .map(|c| {
                    if c < n {
                        m.get(r, c).clone()
                    } else if c - n == r {
                        Exact::one()
                    } else {
                        Exact::zero()
                    }
                })
                .collect()
        })
        .collect();
    for col in 0..n {
        let p = (col..n)
            .find(|&r| !a[r][col].is_zero())
            .expect("the Pade denominator midpoint is non-singular (kernel defect otherwise)");
        a.swap(col, p);
        let piv = a[col][col].clone();
        for x in &mut a[col] {
            *x = div(x, &piv);
        }
        for r in 0..n {
            if r != col && !a[r][col].is_zero() {
                let f = a[r][col].clone();
                let pivot_row = a[col].clone();
                for (x, pv) in a[r].iter_mut().zip(&pivot_row) {
                    *x = sub(x, &mul(&f, pv));
                }
            }
        }
    }
    Mat::from_fn(n, n, |r, c| a[r][n + c].clone())
}

/// Upper bound of `sum_{i >= n} x^i / i!` for `0 <= x < n + 1`, rounded up to `w` bits.
fn exp_tail(x: &Exact, n: u32, w: u32) -> Exact {
    let mut term = Exact::one();
    for i in 1..=n {
        term = round_up(&div(&mul(&term, x), &Exact::from_int(i64::from(i))), w);
    }
    let ratio = div(x, &Exact::from_int(i64::from(n) + 1));
    round_up(&div(&term, &sub(&Exact::one(), &ratio)), w)
}

/// Last index of the error series summed with exact coefficients; the rest is bounded crudely.
const SERIES_LAST: u32 = 90;

/// Bound of `norm_1(q(B) exp(B) - p(B))` for `norm_1(B) <= beta`, rounded up to `w` bits. The
/// error series is `sum_{k >= 27} c_k B^k` with `c_k = sum_j q_j / (k - j)!` (the `[13/13]`
/// approximant matches through `B^26`): the terms `27..=SERIES_LAST` use `|c_k|` exactly, the
/// rest `|c_k| <= sum_j b_j / (k - j)!`.
fn pade_error(b: &[Exact; 14], beta: &Exact, w: u32) -> Exact {
    let mut total = Exact::zero();
    let mut beta_k = (0..27).fold(Exact::one(), |acc, _| round_up(&mul(&acc, beta), w));
    for c in error_coefficients() {
        total = round_up(&add(&total, &mul(c, &beta_k)), w);
        beta_k = round_up(&mul(&beta_k, beta), w);
    }
    let six = Exact::from_int(6);
    // For beta <= 6 every crude term is at least of degree SERIES_LAST + 1 in beta with
    // non-negative coefficients, so crude(beta) <= (beta / 6)^(SERIES_LAST + 1) crude(6).
    let crude = if *beta <= six {
        let ratio = round_up(&div(beta, &six), w);
        mul(&pow_up(&ratio, SERIES_LAST + 1, w), crude_tail_at_six())
    } else {
        crude_tail(b, beta, w)
    };
    total = round_up(&add(&total, &crude), w);
    total
}

/// `sum_j b_j beta^j sum_{i > SERIES_LAST - j} beta^i / i!`: the error series past
/// `SERIES_LAST` with `|c_k| <= sum_j b_j / (k - j)!`.
fn crude_tail(b: &[Exact; 14], beta: &Exact, w: u32) -> Exact {
    let mut total = Exact::zero();
    let mut beta_j = Exact::one();
    for (j, bj) in b.iter().enumerate() {
        let n = SERIES_LAST + 1 - u32::try_from(j).expect("j <= 13");
        let t = round_up(&mul(&mul(bj, &beta_j), &exp_tail(beta, n, w)), w);
        total = round_up(&add(&total, &t), w);
        beta_j = round_up(&mul(&beta_j, beta), w);
    }
    total
}

/// `crude_tail` at `beta = 6` (above `theta_13`, so it bounds every scaled matrix), 64 bits.
fn crude_tail_at_six() -> &'static Exact {
    static T: OnceLock<Exact> = OnceLock::new();
    T.get_or_init(|| crude_tail(&pade_13_coefficients(), &Exact::from_int(6), 64))
}

/// `|c_k|` for `k = 27..=SERIES_LAST`, each rounded up to 64 bits (computed once).
fn error_coefficients() -> &'static [Exact] {
    static C: OnceLock<Vec<Exact>> = OnceLock::new();
    C.get_or_init(|| {
        let b = pade_13_coefficients();
        // inv_fact[n] = 1/n!
        let mut inv_fact = vec![Exact::one()];
        for n in 1..=SERIES_LAST {
            let prev = inv_fact.last().expect("non-empty").clone();
            inv_fact.push(div(&prev, &Exact::from_int(i64::from(n))));
        }
        (27..=SERIES_LAST)
            .map(|k| {
                let mut c = Exact::zero();
                for (j, bj) in b.iter().enumerate() {
                    let j32 = u32::try_from(j).expect("j <= 13");
                    let t = mul(bj, &inv_fact[(k - j32) as usize]);
                    c = if j % 2 == 0 { add(&c, &t) } else { sub(&c, &t) };
                }
                let c = if c.signum() < 0 { -c } else { c };
                round_up(&c, 64)
            })
            .collect()
    })
}

/// `x^n` for `x >= 0`, rounded up to `w` bits after every product (square and multiply).
fn pow_up(x: &Exact, mut n: u32, w: u32) -> Exact {
    let mut base = x.clone();
    let mut acc = Exact::one();
    while n > 0 {
        if n & 1 == 1 {
            acc = round_up(&mul(&acc, &base), w);
        }
        base = round_up(&mul(&base, &base), w);
        n >>= 1;
    }
    acc
}

fn round_up(x: &Exact, w: u32) -> Exact {
    ceil_bits(x, w).to_exact()
}

/// An outward enclosure of `exp(A)` for a square exact matrix `A`, every endpoint a dyadic
/// with at most `prec` mantissa bits; every intermediate is rounded outward to `prec` bits.
///
/// # Panics
/// When `a` is not square; and as a kernel defect (exit class 5) when the preconditioned
/// Pade denominator fails to contract (`norm_1(I - R Q) >= 1`), which `theta_13` excludes for
/// any `prec` of at least a few dozen bits.
pub fn expm_van_loan(a: &Mat<Exact>, prec: u32) -> Mat<Interval<Dyadic>> {
    assert_eq!(a.rows(), a.cols(), "expm_van_loan needs a square matrix");
    let w = prec.max(2);
    let n = a.rows();
    let s = expm_squarings(a);
    let scale = div(&Exact::one(), &pow2(s));
    let bm = a.map(|x| Iv::of(x, w).scale_outward(&scale, w));
    let b = pade_13_coefficients();

    // p(B) and q(B) from the powers B^1 .. B^13.
    let id = identity(n);
    let mut p = id.clone();
    let mut q = id.clone();
    let mut pow = id.clone();
    for (k, bk) in b.iter().enumerate().skip(1) {
        pow = matmul(&pow, &bm, w);
        let term = pow.map(|x| x.scale_outward(bk, w));
        p = zip(&p, &term, |x, y| x.add_outward(y, w));
        q = if k % 2 == 0 {
            zip(&q, &term, |x, y| x.add_outward(y, w))
        } else {
            zip(&q, &term, |x, y| x.sub_outward(y, w))
        };
    }

    // Interval solve Q X = P: R the inverse midpoint (rounded), Krawczyk in full.
    let r = inverse(&q.map(Iv::mid)).map(|x| Iv::point(floor_bits(x, w).to_exact()));
    let c = zip(&id, &matmul(&r, &q, w), |x, y| x.sub_outward(y, w));
    let beta = round_up(&norm_1(&c), w);
    assert!(
        beta < Exact::one(),
        "kernel defect: Pade denominator does not contract (norm_1(I - RQ) >= 1)"
    );
    let one_minus = sub(&Exact::one(), &beta);
    let y = matmul(&r, &p, w);
    let radius = round_up(&div(&norm_1(&y), &one_minus), w);
    let mut x = Mat::from_fn(n, n, |_, _| Iv::sym(&radius));
    for _ in 0..constants().krawczyk_iterations {
        let k = zip(&y, &matmul(&c, &x, w), |u, v| u.add_outward(v, w));
        x = zip(&k, &x, |u, v| {
            u.meet(v)
                .expect("kernel defect: Krawczyk image misses its box")
        });
    }

    // Outward remainder: exp(B) - X lies within norm_1(Q^-1) * pade_error.
    let nb = round_up(&norm_1(&bm), w);
    let qinv = div(&norm_1(&r), &one_minus);
    let delta = round_up(&mul(&qinv, &pade_error(&b, &nb, w)), w);
    if !delta.is_zero() {
        x = x.map(|e| e.add_outward(&Iv::sym(&delta), w));
    }

    for _ in 0..s {
        x = matmul(&x, &x, w);
    }
    x.map(|e| {
        Interval::new(floor_bits(e.lo(), w), ceil_bits(e.hi(), w)).expect("lo <= hi after rounding")
    })
}

#[cfg(test)]
mod tests {
    use super::{Exact, exp_tail};

    #[test]
    fn tail_bounds_the_series() {
        // sum_{i>=2} 1/i! = e - 2 = 0.71828...; the bound is 1/2 / (1 - 1/3) = 3/4.
        assert_eq!(exp_tail(&Exact::one(), 2, 64), Exact::ratio(3, 4).unwrap());
        assert!(exp_tail(&Exact::zero(), 14, 64).is_zero());
    }
}
