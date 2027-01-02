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

fn plain_number(s: &str) -> Option<u32> {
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
                ("sq" | "uq", [m, n]) => match (plain_number(m), plain_number(n)) {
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
    plain_number(&repr[1..]).map(|w| (signed, w))
}

/// One reading of a spelling: `lead`, the respelled type `shown`, its step and its range.
struct Reading {
    lead: String,
    shown: String,
    steps: String,
    signed: bool,
    w: u32,
    n: u32,
    base: u32,
}

impl Reading {
    fn line(&self) -> String {
        let (lo, hi) = mantissa(self.signed, self.w);
        let tail = range(lo, hi, self.n, self.base);
        let (lead, shown, steps) = (&self.lead, &self.shown, &self.steps);
        format!("{lead} `{shown}`{steps}{tail}")
    }
}

fn too_wide(repr: &str, w: u32) -> Found {
    Found {
        name: Some(repr.to_owned()),
        code: "R25223",
        note: format!(
            "`{repr}` is {w} bits: a stored integer is 1 to 64 bits wide; keep it at 64 bits or less"
        ),
    }
}

fn fixed(text: &str, whole: (usize, usize), repr: &str, scale: &str) -> Option<Found> {
    let (signed, w) = repr_width(repr)?;
    if w == 0 || w > 64 {
        return Some(too_wide(repr, w));
    }
    let n = plain_number(scale)?;
    let at = |label: &str| wrap(text, whole, &format!("fixed<{repr}, {label}: {n}>"));
    let mut lines = Vec::new();
    if if signed { n < w } else { n <= w } {
        let r = Reading {
            lead: format!("`frac: {n}` counts binary places:"),
            shown: at("frac"),
            steps: format!(", steps of 2^-{n}, "),
            signed,
            w,
            n,
            base: 2,
        };
        lines.push(r.line());
    }
    if n <= 18 {
        let r = Reading {
            lead: format!("`dec: {n}` counts decimal places:"),
            shown: at("dec"),
            steps: format!(", steps of 10^-{n}, "),
            signed,
            w,
            n,
            base: 10,
        };
        lines.push(r.line());
    }
    if lines.is_empty() {
        return None;
    }
    let note = format!(
        "`fixed<{repr}, {n}>` is an old spelling: the {n} does not say whether it counts binary or decimal places. does the {n} count binary or decimal places?\n{}",
        lines.join("\n")
    );
    Some(Found {
        name: None,
        code: "R25224",
        note,
    })
}

/// The readings of `sq<m, n>` / `uq<m, n>`: as written, and for a signed one the TI `Qm.n` width.
fn quarter_readings(
    text: &str,
    whole: (usize, usize),
    signed: bool,
    m: u32,
    n: u32,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut widths = vec![("as it stood here it was", m + n)];
    if signed {
        widths.push(("a TI \"Qm.n\" has m+n+1 bits:", m + n + 1));
    }
    for (lead, w) in widths {
        if !(1..=64).contains(&w) || (signed && n >= w) || (!signed && n > w) {
            continue;
        }
        let repr = format!("{}{w}", if signed { 'i' } else { 'u' });
        let r = Reading {
            lead: lead.to_owned(),
            shown: wrap(text, whole, &format!("fixed<{repr}, frac: {n}>")),
            steps: format!(": {w} bits, "),
            signed,
            w,
            n,
            base: 2,
        };
        lines.push(r.line());
    }
    lines
}

fn quarter(text: &str, whole: (usize, usize), signed: bool, m: u32, n: u32) -> Option<Found> {
    let lines = quarter_readings(text, whole, signed, m, n);
    if lines.is_empty() {
        return None;
    }
    let old = &text[whole.0..whole.1];
    let name = if signed { "sq" } else { "uq" };
    let ask = if lines.len() > 1 {
        "which one is meant?"
    } else {
        "is that the one meant?"
    };
    let note = format!(
        "`{old}` is an old spelling (`{name}<m, n>`). A fixed-point type names the integer it is stored in.\n{}\n{ask}",
        lines.join("\n")
    );
    Some(Found {
        name: None,
        code: "R25224",
        note,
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
            let places_text = format!("{frac:0>width$}", width = places as usize);
            text.push('.');
            text.push_str(places_text.trim_end_matches('0'));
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

/// Give the last diagnostic the `name` field its registered message asks for.
fn name_last(rd: &mut Rd<'_>, name: String) {
    if let Some(d) = rd.diags.pop() {
        rd.diags.push(d.arg("name", name));
    }
}

/// Raise `f` at `at`: the finding, with the `name` field its registered message asks for.
pub(super) fn raise(rd: &mut Rd<'_>, at: Span, f: Found) -> Stop {
    let stop = rd.user_note(f.code, at, f.note);
    if let Some(name) = f.name {
        name_last(rd, name);
    }
    stop
}
