//! Private pi-free rational helpers (checked ops that panic on a violated precondition).

use regolith_num::Exact;

// frob:accept DUP002 because="checked_op().expect(msg) wrappers; same shape as the band helpers in regolith-uncertain with different messages"
pub(crate) fn add(a: &Exact, b: &Exact) -> Exact {
    a.checked_add(b).expect("pi-free sum")
}

pub(crate) fn sub(a: &Exact, b: &Exact) -> Exact {
    a.checked_sub(b).expect("pi-free difference")
}

pub(crate) fn mul(a: &Exact, b: &Exact) -> Exact {
    a.checked_mul(b).expect("pi-free product")
}

pub(crate) fn div(a: &Exact, b: &Exact) -> Exact {
    a.checked_div(b).expect("non-zero pi-free divisor")
}

pub(crate) fn pow2(e: u32) -> Exact {
    Exact::from_int(2)
        .checked_pow_ratio(i32::try_from(e).expect("small exponent"), 1)
        .expect("2^e")
}
