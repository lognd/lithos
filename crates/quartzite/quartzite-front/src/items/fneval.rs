//! The exact evaluation of a typed body program ([`FnIr`]): the oracle the lowerings of
//! `quartzite-mid` are tested against. Mantissas are `i128`; nothing here rounds but the rounding
//! words, and nothing wraps (an overflow is the typer's finding, not a value).

use crate::types::{FnIr, FnOp, FnRound};

/// `m / b` under the word, `b > 0`.
fn round_div(m: i128, b: i128, mode: FnRound) -> i128 {
    match mode {
        FnRound::Floor => m.div_euclid(b),
        FnRound::Ceil => -(-m).div_euclid(b),
        FnRound::Trunc => m / b,
        FnRound::Round => {
            if m >= 0 {
                (2 * m + b).div_euclid(2 * b)
            } else {
                -((-2 * m + b).div_euclid(2 * b))
            }
        }
        FnRound::RoundEven => {
            let q = m.div_euclid(b);
            match (2 * (m - q * b)).cmp(&b) {
                std::cmp::Ordering::Less => q,
                std::cmp::Ordering::Greater => q + 1,
                std::cmp::Ordering::Equal => q + (q & 1),
            }
        }
    }
}

/// Every node of the program at `inputs` (one mantissa per scalar parameter), with `kernel`
/// giving `sin` (`cos == false`) and `cos` of an angle count in Q15.
pub fn eval_nodes(ir: &FnIr, inputs: &[i128], kernel: &dyn Fn(bool, u16) -> i128) -> Vec<i128> {
    let mut v: Vec<i128> = Vec::with_capacity(ir.nodes.len());
    for n in &ir.nodes {
        let x = match &n.op {
            FnOp::Const(c) => *c,
            FnOp::Param(k) => inputs[*k as usize],
            FnOp::Add(a, b) => v[*a as usize] + v[*b as usize],
            FnOp::Sub(a, b) => v[*a as usize] - v[*b as usize],
            FnOp::Neg(a) => -v[*a as usize],
            FnOp::Mul(a, b) => v[*a as usize] * v[*b as usize],
            FnOp::RoundDiv { x, by, mode } => round_div(v[*x as usize], *by, *mode),
            FnOp::Sat { x, lo, hi } => v[*x as usize].clamp(*lo, *hi),
            FnOp::Max(a, b) => v[*a as usize].max(v[*b as usize]),
            FnOp::Min(a, b) => v[*a as usize].min(v[*b as usize]),
            FnOp::Sin(a) => kernel(false, angle(v[*a as usize])),
            FnOp::Cos(a) => kernel(true, angle(v[*a as usize])),
        };
        v.push(x);
    }
    v
}

/// The stored results of the program at `inputs`, in [`FnIr::results`] order.
pub fn eval_ir(ir: &FnIr, inputs: &[i128], kernel: &dyn Fn(bool, u16) -> i128) -> Vec<i128> {
    let v = eval_nodes(ir, inputs, kernel);
    ir.results.iter().map(|r| v[*r as usize]).collect()
}

/// The angle word of a mantissa: its low 16 bits (an angle is a `rot2<u16>`, so the value is in range).
fn angle(x: i128) -> u16 {
    u16::try_from(x & 0xFFFF).unwrap_or(0)
}
