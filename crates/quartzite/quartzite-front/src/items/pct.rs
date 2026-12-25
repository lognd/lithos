//! `pct<uN>` / `pct<iN>`: a percent held in an integer, an alias over the scaled-number family of
//! section 8 (N14-L491, N14-L492). The scale is `10^-(k+2)` of one, `k` the largest exponent with
//! `100 * 10^k <= max` of the width: one count is `10^-k` percent, 100% is `100 * 10^k` counts.
//! `pct<u16>` has `k = 2`: 100% = 10000, 37.5% = 3750 (one count is 0.01%).
//!
//! This module is the one place a `pct` type is read. A width that cannot hold 100% is
//! `Q25511 pct_width_invalid`; a valid width other than `u8` and `u16` is refused by name as not
//! built (`u8`: `k = 0`, one count is 1%, `100% = 100`, range `0..=255%`; N14-L491 scale).
//! The interval parameter `pct<u16, lo..=hi>` (Q11) narrows the mantissa interval of the type to
//! `lo..=hi` percent, each bound a whole count of the type (a multiple of 0.01% for `u16`), else
//! `Q25514 pct_range_invalid`; `Duty` is the std alias of `pct<u16, 0%..=100%>`. The arithmetic is
//! the section 8 rules over `Num.dec` and the fn-body rational scale; nothing here computes a
//! result.

use crate::types::Num;

/// What a type text is, as far as `pct` goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PctRead {
    /// The text is no `pct` type at all.
    NotPct,
    /// `pct<u8>` or `pct<u16>`: the built widths.
    Built(Num),
    /// A `pct` type this toolchain refuses by name as not built.
    NotBuilt(String),
    /// A `pct` type that cannot be (`Q25511 pct_width_invalid`).
    Invalid(String),
    /// A `pct<u16, lo..=hi>` whose interval cannot be (`Q25514 pct_range_invalid`).
    BadRange(String),
}

/// Why `check_item` refuses a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refuse {
    /// A registered code.
    Code(&'static str),
    /// Valid, and not built.
    NotBuilt,
}

/// The decimal exponent `k` of a width: the largest `k` with `100 * 10^k <= max`, or `None` when
/// even `100` does not fit.
pub(crate) fn percent_exponent(max: u128) -> Option<u32> {
    let mut k = 0_u32;
    let mut at = 100_u128;
    if at > max {
        return None;
    }
    while let Some(next) = at.checked_mul(10) {
        if next > max {
            break;
        }
        at = next;
        k += 1;
    }
    Some(k)
}

/// The mantissa interval of a width `bits`, signed or not; `None` past 64 bits or at 0.
fn interval(signed: bool, bits: u32) -> Option<(i128, i128)> {
    if bits == 0 || bits > 64 {
        return None;
    }
    Some(if signed {
        (-(1_i128 << (bits - 1)), (1_i128 << (bits - 1)) - 1)
    } else {
        (0, (1_i128 << bits) - 1)
    })
}

/// What the std alias `Duty` stands for (Q11).
const DUTY: &str = "pct<u16,0%..=100%>";

/// One bound of a `pct` interval, a percent literal `12`, `37.5` or `0.01` with a `%`, as whole
/// counts of `10^-k` percent; `None` when it is no such literal or is not a whole count.
fn bound(text: &str, k: u32) -> Result<i128, String> {
    let body = text.strip_suffix('%').ok_or_else(|| {
        format!("the bound `{text}` is not a percent literal; write it with `%` (for example `0%`)")
    })?;
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !frac.bytes().all(|b| b.is_ascii_digit())
        || (whole.len() > 1 && whole.starts_with('0'))
    {
        return Err(format!(
            "the bound `{text}` is not a percent literal such as `0%` or `37.5%`"
        ));
    }
    let k = k as usize;
    let (kept, rest) = frac.split_at(frac.len().min(k));
    if rest.bytes().any(|b| b != b'0') {
        return Err(format!(
            "the bound `{text}` is not a whole count: one count is 10^-{k} percent"
        ));
    }
    let digits = format!("{whole}{kept}{}", "0".repeat(k - kept.len()));
    digits
        .parse::<i128>()
        .map_err(|_| format!("the bound `{text}` is too large"))
}

/// `lo%..=hi%` (spaces dropped) inside the storage interval `store`: the mantissa interval.
fn range(text: &str, k: u32, store: (i128, i128)) -> Result<(i128, i128), String> {
    let Some((a, b)) = text.split_once("..=") else {
        return Err(format!(
            "`{text}` is no interval; write `lo%..=hi%` (for example `0%..=100%`)"
        ));
    };
    let (lo, hi) = (bound(a, k)?, bound(b, k)?);
    if lo > hi {
        return Err(format!(
            "the interval `{text}` is empty (the low bound is over the high bound)"
        ));
    }
    if lo < store.0 || hi > store.1 {
        return Err(format!(
            "the interval `{text}` leaves the width's own interval of {}..={} counts",
            store.0, store.1
        ));
    }
    Ok((lo, hi))
}

/// Read `text` (spaces dropped) as a `pct` type.
pub(crate) fn read(text: &str) -> PctRead {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if t == "Duty" {
        return read(DUTY);
    }
    if t == "pct" {
        return PctRead::Invalid(
            "`pct` without a width; write `pct<u16>` (100% is 10000 counts)".to_owned(),
        );
    }
    let Some(inner) = t.strip_prefix("pct<").and_then(|r| r.strip_suffix('>')) else {
        return PctRead::NotPct;
    };
    let (width, extra) = match inner.split_once(',') {
        Some((w, e)) => (w, Some(e)),
        None => (inner, None),
    };
    let invalid = |why: String| PctRead::Invalid(format!("`pct<{inner}>`: {why}"));
    let (signed, digits) = if let Some(d) = width.strip_prefix('u') {
        (false, d)
    } else if let Some(d) = width.strip_prefix('i') {
        (true, d)
    } else {
        return invalid(format!(
            "`{width}` is no integer width; write `pct<u16>` (a float, `bool` or other type holds no percent count)"
        ));
    };
    if digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
        || (digits.len() > 1 && digits.starts_with('0'))
    {
        return invalid(format!(
            "`{width}` is no whole width; write `u<N>` or `i<N>` with N a whole number"
        ));
    }
    let Ok(bits) = digits.parse::<u32>() else {
        return invalid(format!("the width `{width}` is too large"));
    };
    if bits == 0 {
        return invalid("a width of zero holds nothing".to_owned());
    }
    let Some((lo, hi)) = interval(signed, bits) else {
        return invalid(format!(
            "the width `{width}` is over 64 bits; this toolchain reads widths up to 64"
        ));
    };
    let Some(k) = percent_exponent(u128::try_from(hi).unwrap_or(0)) else {
        let least = if signed { "i8" } else { "u7" };
        return invalid(format!(
            "`{width}` holds {lo}..={hi} and cannot hold 100% (100 counts at 1% a count); the least width is `{least}`"
        ));
    };
    if signed || !matches!(bits, 8 | 16) {
        return PctRead::NotBuilt(format!(
            "`pct<{width}{}>` is a valid width (one count is 10^-{k} percent, 100% is 100*10^{k} counts) and is not built; this toolchain builds `pct<u8>` and `pct<u16>` only",
            extra.map_or_else(String::new, |e| format!(", {e}"))
        ));
    }
    let (lo, hi) = match extra {
        None => (lo, hi),
        Some(e) => match range(e, k, (lo, hi)) {
            Ok(r) => r,
            Err(why) => return PctRead::BadRange(format!("`pct<{inner}>`: {why}")),
        },
    };
    // 100% = 10^(k+2) counts at the scale 10^-(k+2) of one
    PctRead::Built(Num {
        lo: i64::try_from(lo).unwrap_or(0),
        hi: i64::try_from(hi).unwrap_or(0),
        frac: 0,
        dec: u8::try_from(k + 2).unwrap_or(u8::MAX),
    })
}

/// The `pct` type tokens of a text (a type position or a body), each `pct` word with the `<..>`
/// that follows it when it has one (balanced), for the pre-scan that refuses what a reader skips.
pub(crate) fn tokens(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= b.len() {
        let word_start = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if word_start
            && &b[i..i + 3] == b"pct"
            && (i + 3 == b.len() || !(b[i + 3].is_ascii_alphanumeric() || b[i + 3] == b'_'))
        {
            let mut j = i + 3;
            while j < b.len() && b[j] == b' ' {
                j += 1;
            }
            if j < b.len() && b[j] == b'<' {
                let mut depth = 0_i32;
                let mut k = j;
                while k < b.len() {
                    match b[k] {
                        b'<' => depth += 1,
                        b'>' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        b';' | b'{' | b'}' | b'\n' => break,
                        _ => {}
                    }
                    k += 1;
                }
                let end = (k + 1).min(b.len());
                out.push(text[i..end].to_owned());
                i = end;
                continue;
            }
            let prev = text[..i].trim_end().chars().next_back();
            let arrow = text[..i].trim_end().ends_with("->");
            if prev == Some(':') || arrow {
                out.push("pct".to_owned());
            }
            i += 3;
            continue;
        }
        i += 1;
    }
    out
}

/// Check every `pct` type written in `text` (an item, `//` comments dropped): the first that cannot
/// be is `Err((Code("Q25511"), why))` (`pct_width_invalid`) or `Q25514` (`pct_range_invalid`), the
/// first valid and not built is `Err((NotBuilt, why))` (refused by name). A text with only built
/// `pct` types or none is `Ok`.
pub(crate) fn check_item(text: &str) -> Result<(), (Refuse, String)> {
    let code: String = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    for tok in tokens(&code) {
        match read(&tok) {
            PctRead::Invalid(why) => return Err((Refuse::Code("Q25511"), why)),
            PctRead::BadRange(why) => return Err((Refuse::Code("Q25514"), why)),
            PctRead::NotBuilt(why) => return Err((Refuse::NotBuilt, why)),
            PctRead::Built(_) | PctRead::NotPct => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponent_table() {
        assert_eq!(percent_exponent(99), None);
        assert_eq!(percent_exponent(100), Some(0));
        assert_eq!(percent_exponent(127), Some(0));
        assert_eq!(percent_exponent(255), Some(0));
        assert_eq!(percent_exponent(999), Some(0));
        assert_eq!(percent_exponent(1000), Some(1));
        assert_eq!(percent_exponent(65535), Some(2));
        assert_eq!(percent_exponent(u128::from(u32::MAX)), Some(7));
        assert_eq!(percent_exponent(u128::from(u64::MAX)), Some(17));
    }

    #[test]
    fn widths_one_by_one() {
        for n in 1..=6 {
            assert!(
                matches!(read(&format!("pct<u{n}>")), PctRead::Invalid(_)),
                "u{n}"
            );
        }
        for n in 1..=7 {
            assert!(
                matches!(read(&format!("pct<i{n}>")), PctRead::Invalid(_)),
                "i{n}"
            );
        }
        for t in [
            "pct<u7>", "pct<i8>", "pct<i16>", "pct<u32>", "pct<u64>", "pct<i64>",
        ] {
            assert!(matches!(read(t), PctRead::NotBuilt(_)), "{t}");
        }
        assert_eq!(
            read("pct<u16>"),
            PctRead::Built(Num {
                lo: 0,
                hi: 65535,
                frac: 0,
                dec: 4
            })
        );
        for t in [
            "pct",
            "pct<>",
            "pct<u0>",
            "pct<i0>",
            "pct<u1.5>",
            "pct<f32>",
            "pct<f64>",
            "pct<bool>",
            "pct<u016>",
            "pct<u65>",
            "pct<i65>",
            "pct<u99999999999>",
            "pct<16>",
            "pct<U16>",
            "pct<u-1>",
            "pct<u+16>",
            "pct<u16.0>",
            "pct<uN>",
        ] {
            assert!(matches!(read(t), PctRead::Invalid(_)), "{t}");
        }
        // the ranged type (Q11): the mantissa interval is the written percent interval
        let ranged = |lo: i64, hi: i64| {
            PctRead::Built(Num {
                lo,
                hi,
                frac: 0,
                dec: 4,
            })
        };
        assert_eq!(read("pct<u16, 0%..=100%>"), ranged(0, 10000));
        assert_eq!(read("Duty"), ranged(0, 10000));
        assert_eq!(read("pct<u16, 10% ..= 37.5%>"), ranged(1000, 3750));
        assert_eq!(read("pct<u16, 0.01%..=655.35%>"), ranged(1, 65535));
        assert_eq!(read("pct<u16, 0%..=0%>"), ranged(0, 0));
        assert_eq!(read("pct<u16, 0.500%..=1%>"), ranged(50, 100));
        for t in [
            "pct<u16, 0%..=655.36%>", // over the width
            "pct<u16, 50%..=10%>",    // empty
            "pct<u16, 0.005%..=1%>",  // off the 0.01% step
            "pct<u16, 0..=1>",        // no percent sign
            "pct<u16, 0%>",           // no interval
            "pct<u16, 0%..100%>",     // half open
            "pct<u16, -1%..=1%>",     // below the width
            "pct<u16, 1e2%..=1%>",    // no exponent
            "pct<u16, %..=1%>",
            "pct<u16, 007%..=100%>",
            "pct<u16, 0%..=100%, 5>",
        ] {
            assert!(matches!(read(t), PctRead::BadRange(_)), "{t}");
        }
        // a width that is no width or cannot hold 100% keeps Q25511 whatever the interval says
        assert!(matches!(read("pct<u6, 0%..=100%>"), PctRead::Invalid(_)));
        // a valid width other than u8 and u16 stays not built, with or without an interval
        assert!(matches!(read("pct<u32, 0%..=100%>"), PctRead::NotBuilt(_)));
        assert!(matches!(read("pct<i8, 0%..=100%>"), PctRead::NotBuilt(_)));
        assert_eq!(read("Duty3"), PctRead::NotPct);
        assert_eq!(read("fixed<i16, frac: 13>"), PctRead::NotPct);
        assert_eq!(read("u16"), PctRead::NotPct);
    }

    #[test]
    fn pct_u8_is_built_at_one_percent_a_count() {
        // `u8`: one count is 1%, 100% = 100, range 0..=255% (N14-L491)
        assert_eq!(
            read("pct<u8>"),
            PctRead::Built(Num {
                lo: 0,
                hi: 255,
                frac: 0,
                dec: 2
            })
        );
        let ranged8 = |lo: i64, hi: i64| {
            PctRead::Built(Num {
                lo,
                hi,
                frac: 0,
                dec: 2,
            })
        };
        assert_eq!(read("pct<u8, 0%..=100%>"), ranged8(0, 100));
        assert_eq!(read("pct<u8, 10% ..= 90%>"), ranged8(10, 90));
        assert_eq!(read("pct<u8, 0%..=255%>"), ranged8(0, 255));
        assert_eq!(read("pct<u8, 7.0%..=100.00%>"), ranged8(7, 100));
        for t in [
            "pct<u8, 0%..=256%>",   // over the width
            "pct<u8, 50%..=10%>",   // empty
            "pct<u8, 0.5%..=1%>",   // off the 1% step
            "pct<u8, 0%..=99.01%>", // off the 1% step
            "pct<u8, -1%..=1%>",    // below the width
            "pct<u8, 0..=1>",       // no percent sign
        ] {
            assert!(matches!(read(t), PctRead::BadRange(_)), "{t}");
        }
    }

    #[test]
    fn token_scan() {
        assert_eq!(
            tokens("fn f(x: pct<u16>) -> pct<u5> {}"),
            ["pct<u16>", "pct<u5>"]
        );
        assert_eq!(tokens("let pct_x = 1; // pctx"), Vec::<String>::new());
        assert_eq!(tokens("a: pct"), ["pct"]);
        assert_eq!(tokens("pct<u16, 0%..=100%>"), ["pct<u16, 0%..=100%>"]);
    }
}
