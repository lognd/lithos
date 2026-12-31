//! `assumed(<slug>, because: "..", expires: "..")`: the counted waiver trailer (cuprite 7.3,
//! decisions N14-L901, N14-L902). A malformed waiver is `R10201 syntax_unexpected` naming the
//! field; an unknown slug is `R20201 name_unresolved` with the nearest names.

use regolith_diag::{Code, Diagnostic, Registry};

use crate::board::Waiver;
use crate::cursor::{Cursor, Failure, Pos, span_of};

/// The closed reason words (lithos 2.4.3, 4.11) a waiver may name besides a registry slug.
const REASON_WORDS: &[&str] = &[
    "missing_fact",
    "missing_evidence",
    "mechanical",
    "bounded",
    "timeout",
    "trace",
    "bound",
    "layout_tool",
    "missing_fairness",
    "bound_k",
    "vacuous",
    "bmc_unavailable",
    "uninitialized_read",
    "no_prover",
    "heat_unplaced",
    "envelope",
    "no_bracket",
    "nonlinear",
    "johnson_out_of_range",
    "euler_out_of_range",
    "no_section",
    "no_polymer_method",
    "wall_not_thin",
    "rotation_unconstrained",
    "lever_arm",
    "vds_monitor_unavailable",
    "singular_hessian",
    "no_watchdog_line",
    "no_node",
    "mode_unmapped",
    "conductance_upper",
    "net_not_chain",
    "enclosure_limit",
    "exact_cap",
    "zone_unsupported",
    "clamp_missing",
];

/// Cuprite waiver names that are not (yet) registry rows.
const CUPRITE_WORDS: &[&str] = &[
    "net_unreachable",
    "floating_ok",
    "theta_ja_unwaived",
    "theta_jp_unwaived",
    "sleep_inputs",
    "sole_source",
    "pull_path",
    "thermal_unchecked",
    "reference_loop",
];

/// Every name a waiver slug may be, sorted and unique.
fn known() -> Vec<String> {
    let mut all: Vec<String> = Registry::builtin()
        .rows()
        .iter()
        .map(|r| r.slug().to_owned())
        .chain(REASON_WORDS.iter().map(|s| (*s).to_owned()))
        .chain(CUPRITE_WORDS.iter().map(|s| (*s).to_owned()))
        .collect();
    all.sort();
    all.dedup();
    all
}

/// Edit distance between two words: one row of the table per char of `a`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let first: Vec<usize> = (0..=b.len()).collect();
    let last = a.chars().enumerate().fold(first, |prev, (i, ca)| {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != *cb);
            let best = sub.min(prev[j + 1] + 1).min(cur[j] + 1);
            cur.push(best);
        }
        cur
    });
    last.last().copied().unwrap_or(0)
}

/// Up to three names nearest to `word`, close ones only.
fn nearest(word: &str, names: &[String]) -> Vec<String> {
    let limit = (word.len() / 3).max(2);
    let mut near: Vec<(usize, &String)> = names
        .iter()
        .map(|n| (distance(word, n), n))
        .filter(|(d, _)| *d <= limit)
        .collect();
    near.sort();
    near.into_iter().take(3).map(|(_, n)| n.clone()).collect()
}

/// `R20201 name_unresolved` at the slug, with the nearest names.
fn unresolved(slug: &str, at: &Pos, names: &[String]) -> Failure {
    let code: Code = "R20201".parse().expect("a registered code literal");
    let line = format!("{}:{}", at.line, at.col);
    let mut d = Diagnostic::new(code)
        .span(span_of(at))
        .arg("name", slug)
        .arg("span", line);
    let near = nearest(slug, names);
    if !near.is_empty() {
        let list: Vec<String> = near.iter().map(|n| format!("`{n}`")).collect();
        d = d.note(format!("Nearest: {}.", list.join(", ")));
    }
    Failure::User(vec![d])
}

/// `R10201 syntax_unexpected` naming the waiver field.
fn malformed(at: &Pos, what: &str) -> Failure {
    Failure::user_note("R10201", at, format!("in `assumed(..)`: {what}"))
}

/// Whether `text` is written `dddd-dd-dd`.
fn date_shape(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, ch)| i == 4 || i == 7 || ch.is_ascii_digit())
}

/// The year, month and day of `YYYY-MM-DD`; `None` for any other shape.
fn date_parts(text: &str) -> Option<(u32, u32, u32)> {
    if !date_shape(text) {
        return None;
    }
    let num = |r: std::ops::Range<usize>| text[r].parse::<u32>().ok();
    Some((num(0..4)?, num(5..7)?, num(8..10)?))
}

/// Days in month `m` of year `y`; 0 for a month that does not exist.
fn days_in(y: u32, m: u32) -> u32 {
    let leap = (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// `YYYY-MM-DD`, a real calendar date.
fn is_date(text: &str) -> bool {
    date_parts(text).is_some_and(|(y, m, d)| (1..=days_in(y, m)).contains(&d))
}

/// After the word `assumed`: one counted waiver.
pub(crate) fn read(c: &mut Cursor<'_>, at: Pos, owner: &str) -> Result<Waiver, Failure> {
    read_late(c, at, owner)?
}

/// After the word `assumed`: one counted waiver. The outer failure is one inside the
/// parentheses, where the reader cannot go on; the inner is a wrong field found at the closing
/// parenthesis, with the waiver stepped past, so a caller may keep it and go on.
pub(crate) fn read_late(
    c: &mut Cursor<'_>,
    at: Pos,
    owner: &str,
) -> Result<Result<Waiver, Failure>, Failure> {
    c.expect("(")?;
    let slug_at = c.pos();
    let slug = c.word()?.to_owned();
    let names = known();
    if !names.contains(&slug) {
        return Err(unresolved(&slug, &slug_at, &names));
    }
    let (mut because, mut expires) = (None, None);
    while c.eat(",") {
        if c.peek() == ")" {
            break;
        }
        let key_at = c.pos();
        let key = c.word()?;
        c.expect(":")?;
        let value_at = c.pos();
        let text = c.next();
        let value = text
            .strip_prefix('"')
            .and_then(|t| t.strip_suffix('"'))
            .ok_or_else(|| malformed(&value_at, &format!("`{key}` is not a string")))?
            .to_owned();
        let slot = match key {
            "because" => &mut because,
            "expires" => &mut expires,
            other => return Err(malformed(&key_at, &format!("unknown field `{other}`"))),
        };
        if slot.replace(value).is_some() {
            return Err(malformed(&key_at, &format!("`{key}` is given twice")));
        }
    }
    let end_at = c.pos();
    c.expect(")")?;
    Ok(fields(slug, because, expires, &end_at, at, owner))
}

/// The waiver of the fields read, or the failure of the first wrong one.
fn fields(
    slug: String,
    because: Option<String>,
    expires: Option<String>,
    end_at: &Pos,
    at: Pos,
    owner: &str,
) -> Result<Waiver, Failure> {
    let because = because
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| malformed(end_at, "`because` is missing or empty"))?;
    let expires = expires.ok_or_else(|| malformed(end_at, "`expires` is missing"))?;
    if !is_date(&expires) {
        let what = format!("`expires` is `{expires}`, not a date written YYYY-MM-DD");
        return Err(malformed(end_at, &what));
    }
    Ok(Waiver {
        slug,
        because,
        expires,
        at,
        owner: owner.to_owned(),
    })
}
