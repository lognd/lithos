//! The initial value of a `shared` object of `pct` type (N14-L585): a `%` literal exact at the
//! field's scale, inside its interval. The decimals a literal may carry are its written
//! decimals, type-based (the stored scale is `10^-dec` of a fraction, so `pct<u8>` holds whole
//! percents and `pct<u16>` two percent decimals): more written decimals is `R25009
//! fixed_precision_lost` whatever the value, a value outside the interval is `R25001
//! narrowing_without_mode`, a bare number is `Q25512 pct_literal_unitless`. A name or another
//! form is left to the mid end, which refuses what it cannot build.

use regolith_syntax::Span;

use super::{R, Rd, V, Val};
use crate::types::Num;

/// Check `v` as the initial value of a `pct` field of scale `n` (`n.dec` is 2 or more).
pub(super) fn check(rd: &mut Rd<'_>, n: &Num, v: &Val) -> R<()> {
    match &v.v {
        V::Neg(inner) => match &inner.v {
            V::Int(_) => Err(unitless(rd, v.span, "a negative number")),
            V::Qty(t) => qty(rd, n, t, true, v.span),
            _ => Ok(()),
        },
        V::Int(i) => Err(unitless(rd, v.span, &i.to_string())),
        V::Qty(t) => qty(rd, n, t, false, v.span),
        _ => Ok(()),
    }
}

fn unitless(rd: &mut Rd<'_>, at: Span, text: &str) -> super::Stop {
    rd.user_note(
        "Q25512",
        at,
        format!(
            "`{text}` is a bare number where a `pct` value is expected; write it with `%` (for \
             example `37.5%`)"
        ),
    )
}

fn qty(rd: &mut Rd<'_>, n: &Num, text: &str, neg: bool, at: Span) -> R<()> {
    let digits = text.trim_end_matches(|c: char| !(c.is_ascii_digit() || c == '.'));
    let unit = &text[digits.len()..];
    if unit.is_empty() {
        return Err(unitless(rd, at, text));
    }
    if unit != "%" {
        return Err(rd.user_note(
            "R25301",
            at,
            format!("`{text}` is not a percentage; a `pct` value is written with `%`"),
        ));
    }
    let clean: String = digits.chars().filter(|c| *c != '_').collect();
    let (whole, frac) = clean.split_once('.').unwrap_or((&clean, ""));
    let (Ok(mant), Some(written)) = (
        format!("{whole}{frac}").parse::<i128>(),
        u32::try_from(frac.len()).ok(),
    ) else {
        return Ok(());
    };
    // percent decimals the stored scale holds: one count is 10^-dec of a fraction
    let held = u32::from(n.dec).saturating_sub(2);
    if written > held {
        return Err(rd.user_note(
            "R25009",
            at,
            format!(
                "`{text}` writes {written} percent decimals and this `pct` holds {held}; a \
                 written decimal is a claim of precision, so write at most {held} (or use a \
                 `pct` of finer scale)"
            ),
        ));
    }
    let m = 10_i128
        .checked_pow(held - written)
        .and_then(|k| k.checked_mul(mant))
        .and_then(|x| x.checked_mul(1_i128 << n.frac));
    let Some(m) = m else { return Ok(()) };
    let m = if neg { -m } else { m };
    if m < i128::from(n.lo) || m > i128::from(n.hi) {
        return Err(rd.user_note(
            "R25001",
            at,
            format!(
                "`{}{text}` is outside the interval {}..={} of this `pct` (counts of 10^-{})",
                if neg { "-" } else { "" },
                n.lo,
                n.hi,
                n.dec
            ),
        ));
    }
    Ok(())
}
