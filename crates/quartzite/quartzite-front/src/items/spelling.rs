//! The old fixed-point spellings and the widths past 64 (decision N14-M240): `sq<m, n>`,
//! `uq<m, n>` and an unlabeled `fixed<iW, n>` are `R25224 fixed_point_spelling`, a width over 64 is
//! `R25223 int_width_invalid`. The message says what each reading is and asks which is meant; it
//! offers no edit. `sq`/`uq` with three arguments (a range) are another form and are not read here.

use regolith_syntax::Span;

use super::{Rd, Stop};

/// One spelling found in a type's text: where it is (byte range) and what it says.
pub(super) struct Found {
    /// The `name` field of the registered message, when it has one.
    pub(super) name: Option<String>,
    pub(super) note: String,
    pub(super) code: &'static str,
}

/// The finding for the first old spelling or over-wide integer in `text`, as a stop at `at`.
pub(super) fn spelling_stop(rd: &mut Rd<'_>, at: Span, text: &str) -> Option<Stop> {
    let f = find(text)?;
    Some(raise(rd, at, f))
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The byte range of the `<..>` argument text after `open` (the index of `<`), with nesting.
fn args_at(text: &str, open: usize) -> Option<(usize, usize)> {
    let mut depth = 0usize;
    for (i, c) in text[open..].char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return Some((open + 1, open + i));
                }
            }
            _ => {}
        }
    }
    None
}

/// The top-level comma-separated pieces of `s`, trimmed.
fn split_args(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut from) = (0usize, 0usize);
    for (i, c) in s.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(s[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[from..].trim());
    out
}

fn digits(s: &str) -> Option<u32> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

pub(super) fn find(text: &str) -> Option<Found> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if !is_word(b[i]) || (i > 0 && is_word(b[i - 1])) {
            i += 1;
            continue;
        }
        let end = i + b[i..].iter().take_while(|c| is_word(**c)).count();
        let word = &text[i..end];
        if matches!(word, "sq" | "uq" | "fixed")
            && text[end..].starts_with('<')
            && let Some((a, z)) = args_at(text, end)
        {
            let args = split_args(&text[a..z]);
            let whole = (i, z + 1);
            let found = match (word, args.as_slice()) {
                ("sq" | "uq", [m, n]) => match (digits(m), digits(n)) {
                    (Some(m), Some(n)) => quarter(text, whole, word == "sq", m, n),
                    _ => None,
                },
                ("fixed", [repr, scale]) => fixed(text, whole, repr, scale),
                _ => None,
            };
            if found.is_some() {
                return found;
            }
        }
        i = end;
    }
    None
}

/// `(sign, bits)` of an `iW`/`uW` repr.
fn repr_width(repr: &str) -> Option<(bool, u32)> {
    let signed = match repr.as_bytes().first()? {
        b'i' => true,
        b'u' => false,
        _ => return None,
    };
    digits(&repr[1..]).map(|w| (signed, w))
}

fn fixed(text: &str, whole: (usize, usize), repr: &str, scale: &str) -> Option<Found> {
    let (signed, w) = repr_width(repr)?;
    if w == 0 || w > 64 {
        return Some(Found {
            name: Some(repr.to_owned()),
            code: "R25223",
            note: format!(
                "`{repr}` is {w} bits: a stored integer is 1 to 64 bits wide; keep it at 64 bits or less"
            ),
        });
    }
    let n = digits(scale)?;
    let binary_ok = if signed { n < w } else { n <= w };
    let mut lines = Vec::new();
    if binary_ok {
        let (lo, hi) = mantissa(signed, w);
        lines.push(format!(
            "`frac: {n}` counts binary places: `{}`, steps of 2^-{n}, {}",
            wrap(text, whole, &format!("fixed<{repr}, frac: {n}>")),
            range(lo, hi, n, 2)
        ));
    }
    if n <= 18 {
        let (lo, hi) = mantissa(signed, w);
        lines.push(format!(
            "`dec: {n}` counts decimal places: `{}`, steps of 10^-{n}, {}",
            wrap(text, whole, &format!("fixed<{repr}, dec: {n}>")),
            range(lo, hi, n, 10)
        ));
    }
    if lines.is_empty() {
        return None;
    }
    Some(Found {
        name: None,
        code: "R25224",
        note: format!(
            "`fixed<{repr}, {n}>` is an old spelling: the {n} does not say whether it counts binary or decimal places. does the {n} count binary or decimal places?\n{}",
            lines.join("\n")
        ),
    })
}

fn quarter(text: &str, whole: (usize, usize), signed: bool, m: u32, n: u32) -> Option<Found> {
    let old = &text[whole.0..whole.1];
    let name = if signed { "sq" } else { "uq" };
    let mut lines = Vec::new();
    let mut reading = |signed: bool, w: u32, what: &str| {
        if !(1..=64).contains(&w) || (signed && n >= w) || (!signed && n > w) {
            return;
        }
        let repr = format!("{}{w}", if signed { 'i' } else { 'u' });
        let (lo, hi) = mantissa(signed, w);
        lines.push(format!(
            "{what} `{}`: {w} bits, {}",
            wrap(text, whole, &format!("fixed<{repr}, frac: {n}>")),
            range(lo, hi, n, 2)
        ));
    };
    reading(signed, m + n, "as it stood here it was");
    if signed {
        reading(true, m + n + 1, "a TI \"Qm.n\" has m+n+1 bits:");
    }
    if lines.is_empty() {
        return None;
    }
    let ask = if lines.len() > 1 {
        "which one is meant?"
    } else {
        "is that the one meant?"
    };
    Some(Found {
        name: None,
        code: "R25224",
        note: format!(
            "`{old}` is an old spelling (`{name}<m, n>`). A fixed-point type names the integer it is stored in.\n{}\n{ask}",
            lines.join("\n")
        ),
    })
}

fn mantissa(signed: bool, w: u32) -> (i128, i128) {
    if signed {
        (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1)
    } else {
        (0, (1i128 << w) - 1)
    }
}

/// `lo..=hi` as values: the mantissas over `base^n`, in exact decimal.
fn range(lo: i128, hi: i128, n: u32, base: u32) -> String {
    format!("{}..={}", scaled(lo, n, base), scaled(hi, n, base))
}

/// `m / base^n` as an exact decimal text (`8191.75`), or the quotient written out when it does not fit.
fn scaled(mantissa: i128, places: u32, base: u32) -> String {
    let neg = mantissa < 0;
    let mag = mantissa.unsigned_abs();
    let exact = (|| {
        let num = if base == 10 {
            mag
        } else {
            mag.checked_mul(5u128.checked_pow(places)?)?
        };
        let tens = 10u128.checked_pow(places)?;
        let (whole, frac) = (num / tens, num % tens);
        let mut text = whole.to_string();
        if frac != 0 {
            let digits = format!("{frac:0>width$}", width = places as usize);
            text.push('.');
            text.push_str(digits.trim_end_matches('0'));
        }
        Some(text)
    })();
    let body = exact.unwrap_or_else(|| format!("{mag}/{base}^{places}"));
    if neg { format!("-{body}") } else { body }
}

/// `text` with the spelling at `whole` replaced by `new` (a dimension keeps its wrapper).
fn wrap(text: &str, whole: (usize, usize), new: &str) -> String {
    format!("{}{new}{}", &text[..whole.0], &text[whole.1..])
}

/// Raise `f` at `at`: the finding, with the `name` field its registered message asks for.
pub(super) fn raise(rd: &mut Rd<'_>, at: Span, f: Found) -> Stop {
    let stop = rd.user_note(f.code, at, f.note);
    if let Some(name) = f.name
        && let Some(d) = rd.diags.pop()
    {
        rd.diags.push(d.arg("name", name));
    }
    stop
}
