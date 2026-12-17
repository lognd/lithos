//! A conversion between scales of which one is decimal (`pct<u16>`, N14-L491/L492): the value is
//! `m * 2^-frac * 10^-dec`, so `.to` multiplies the mantissa by `num / den`, the ratio of the two
//! scale denominators in lowest terms, with the rounding word named for `den > 1`.
//!
//! Exact or refused: a product that leaves one i32 word, a ratio past i32, a missing rounding
//! word on a coarsening conversion and a `.wrap` are refused by name, never approximated.

use quartzite_front::{Num, RangeMode, Round};
use quartzite_lir::SpanPos;

use super::field::scale_den;
use super::{ArithOp, DivMode, FnBuilder, Value, unsupported};
use crate::types::MidFailure;

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// `x / den` under `round`, in i128 (the interval of a scaled value).
fn rounded(x: i128, den: i128, round: Option<Round>) -> i128 {
    let (q, r) = (x.div_euclid(den), x.rem_euclid(den));
    match round {
        None | Some(Round::Floor) => q,
        Some(Round::Ceil) => q + i128::from(r != 0),
        Some(Round::Trunc) => q + i128::from(r != 0 && x < 0),
        // ties away from zero
        Some(Round::Nearest) => {
            let twice = 2 * r;
            if twice > den || (twice == den && x >= 0) {
                q + 1
            } else {
                q
            }
        }
    }
}

impl FnBuilder<'_> {
    /// `v` of `from` at the scale of `to`, one of which is decimal.
    pub(super) fn convert_decimal(
        &mut self,
        value: Value,
        from: Num,
        to: Num,
        round: Option<Round>,
        range: Option<RangeMode>,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        if range == Some(RangeMode::Wrap) {
            return Err(unsupported(
                "a `.wrap` on or from a decimal scale (`pct<u16>`) is not built",
            ));
        }
        let (Some(from_den), Some(to_den)) =
            (scale_den(from.frac, from.dec), scale_den(to.frac, to.dec))
        else {
            return Err(unsupported("a decimal scale past 62 bits"));
        };
        let word_max = i128::from(i32::MAX);
        let (from_den, to_den) = (i128::from(from_den), i128::from(to_den));
        let g = gcd(from_den, to_den);
        let (num, den) = (to_den / g, from_den / g);
        if num > word_max || den > word_max {
            return Err(unsupported(
                "a decimal conversion whose scale ratio leaves one i32 word",
            ));
        }
        if den > 1 && round.is_none() {
            return Err(unsupported(
                "a decimal conversion that coarsens the scale without a rounding word",
            ));
        }
        let (lo, hi) = (i128::from(from.lo) * num, i128::from(from.hi) * num);
        if lo < i128::from(i32::MIN) || hi > word_max {
            return Err(unsupported(
                "a decimal conversion whose product leaves one i32 word",
            ));
        }
        let mut v = value;
        if num != 1 {
            let k = self.word(i64::try_from(num).expect("a word"), at);
            v = self.arith(ArithOp::Mul, v, k, at);
        }
        if den != 1 {
            let k = self.word(i64::try_from(den).expect("a word"), at);
            v = match round {
                Some(Round::Trunc) => self.trunc_div(v, k, at).0,
                Some(Round::Ceil) => self.divide(DivMode::Ceil, v, k, 0, at),
                Some(Round::Nearest) => self.divide(DivMode::Nearest, v, k, 0, at),
                _ => self.divide(DivMode::Floor, v, k, 0, at),
            };
        }
        let scaled = Num {
            lo: i64::try_from(rounded(lo, den, round)).expect("a word"),
            hi: i64::try_from(rounded(hi, den, round)).expect("a word"),
            ..to
        };
        self.range_word(v, scaled, to, range, at)
    }
}
