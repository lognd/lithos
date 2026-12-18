//! The `policy` item (quartzite 27.5): `..std.policy`, dotted keys, a word, an integer, and
//! `<word> assumed(because: "..", expires: "..")`, one counted waiver (27.4).
//!
//! Every key is one of 27.5 or refused: a deleted entry is `Q10321 spelling_deleted_policy_entry`,
//! a key this toolchain does not know is a located refusal. A std entry set to a value that
//! relaxes it without `assumed(..)` is `Q17203 policy_relaxation_unwaived`; a waiver without a
//! non-empty `because:` is `Q10207 waiver_because_missing`, without `expires:` `Q10211
//! waiver_expires_missing`. Over the resolved record, [`decisions`] raises `Q07216
//! decision_startup_identity_missing` (stage 0) and `R26344 waiver_ceiling_exceeded`.

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::{R, Rd, Stop, Tt, Unsup, V, Val, entry_trees, is_punct, unsupported_at, value, word};
use crate::types::{Policy, PolicyEntry, PolicyValue};

/// The 14 entries of `std.policy`, in the order 27.5 prints them.
const STD_POLICY: [(&str, StdValue); 14] = [
    ("task.budget", StdValue::Word("explicit")),
    ("supervision.watchdog", StdValue::Word("required")),
    ("startup.reset_cause", StdValue::Word("must_read")),
    ("actuator.safe_state", StdValue::Word("required")),
    ("input.bounce", StdValue::Word("required")),
    ("control.plant_must_be_derived", StdValue::Word("true")),
    ("time.tick_tolerance", StdValue::Word("0%")),
    ("fp.contract", StdValue::Word("off")),
    ("fp.ftz", StdValue::Word("off")),
    ("control.residual_splits", StdValue::Int(64)),
    ("const_eval.fuel", StdValue::Int(10_000_000)),
    ("lint.naming", StdValue::Word("error")),
    ("lint.error_absorb", StdValue::Word("report")),
    ("lint.loop_bound_is_for", StdValue::Word("report")),
];

/// The std entries that are limits: a written value only moves where the build fails (27.5).
const LIMITS: [&str; 2] = ["control.residual_splits", "const_eval.fuel"];

/// The ceilings and ladder settings, and the program values, of 27.5: no std value, so no
/// relaxation.
const OTHER_KEYS: [&str; 18] = [
    "waivers",
    "dep_waivers",
    "retire_waivers",
    "min_serials",
    "retire_age_report",
    "retests",
    "task.deadline",
    "startup.identity",
    "pins.unused",
    "adc.rails",
    "adc.alias_margin",
    "rot3.err_bound",
    "anytime.diverges_after",
    "filter.realization",
    "filter.rounding",
    "int.compound_assign",
    "input.level_retries",
    "input.remask_bus_retries",
];

/// The deleted entries of 27.5, `Q10321 spelling_deleted_policy_entry`.
const DELETED: [&str; 7] = [
    "supervision.restart_escalation",
    "supervision.persistent_error",
    "part.on_init_error",
    "adc.bandwidth",
    "input.condition_remask",
    "timing.overrun",
    "lint.decided_compare",
];

#[derive(Clone, Copy)]
enum StdValue {
    Word(&'static str),
    Int(u64),
}

/// The std entries as [`PolicyEntry`] values.
fn std_entries() -> Vec<PolicyEntry> {
    STD_POLICY
        .iter()
        .map(|(k, v)| PolicyEntry {
            key: Symbol::new(*k),
            value: match v {
                StdValue::Word(w) => PolicyValue::Word(Symbol::new(*w)),
                StdValue::Int(n) => PolicyValue::Int(*n),
            },
            from_std: true,
        })
        .collect()
}

/// Read `policy { .. }`. An entry the program writes replaces the std entry of its key in place;
/// a new key follows the std entries in source order.
pub(super) fn read(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Policy> {
    let [_, Tt::Block(block)] = ts else {
        return Err(unsupported_at(
            ts.get(1..).unwrap_or_default(),
            rd.src,
            "`policy { ..std.policy, <key>: <value>, .. }`",
        )
        .into());
    };
    let mut entries: Vec<PolicyEntry> = Vec::new();
    let mut waivers = 0u32;
    let mut user = false;
    for e in block.entries() {
        let ets = entry_trees(e, rd.src);
        if ets.first().is_some_and(|t| is_punct(t, rd.src, "..")) {
            let v = value(&ets, rd.src)?;
            if v.v != V::Spread(vec!["std".to_owned(), "policy".to_owned()]) {
                return Err(rd
                    .unsupported_val_as(&v, "the spread `..std.policy` only")
                    .into());
            }
            if !entries.is_empty() {
                return Err(Unsup::new(
                    "..",
                    e.span,
                    "`..std.policy` after an entry; write it first in the record",
                )
                .into());
            }
            entries = std_entries();
            continue;
        }
        let (key, v) = keyed(rd, &ets)?;
        let pv = match entry_value(rd, &v)
            .and_then(|pv| check_entry(rd, &key, &pv, e.span).map(|()| pv))
        {
            Ok(pv) => pv,
            Err(Stop::User) => {
                user = true;
                continue;
            }
            Err(d) => return Err(d),
        };
        under_ceiling(rd, &key, &pv, e.span)?;
        if matches!(pv, PolicyValue::Waived { .. }) {
            waivers += 1;
        }
        let entry = PolicyEntry {
            key: Symbol::new(key.clone()),
            value: pv,
            from_std: false,
        };
        match entries.iter_mut().find(|p| p.key.as_str() == key) {
            Some(slot) if slot.from_std => *slot = entry,
            Some(_) => {
                return Err(Unsup::new(
                    key.clone(),
                    e.span,
                    format!("the policy key `{key}` written twice; write each key once"),
                )
                .into());
            }
            None => entries.push(entry),
        }
    }
    if user {
        return Err(Stop::User);
    }
    Ok(Policy {
        entries,
        waivers,
        span: rd.span(span),
    })
}

/// An entry that no std value covers: a ceiling or a program value of 27.5.
fn check_program_value(key: &str, pv: &PolicyValue, span: Span) -> R<()> {
    if !OTHER_KEYS.contains(&key) {
        return Err(Unsup::new(
            key,
            span,
            format!(
                "the policy key `{key}`; this toolchain reads the 14 `std.policy` entries, \
                 the ceilings and the program values of quartzite 27.5"
            ),
        )
        .into());
    }
    if matches!(pv, PolicyValue::Waived { .. }) && key != "startup.identity" {
        return Err(Unsup::new(
            key,
            span,
            format!(
                "a waiver on `{key}`, which has no std value to relax; quartzite 27.4 lists \
                 no clause waiver for it"
            ),
        )
        .into());
    }
    if key == "pins.unused" {
        let mode = match pv {
            PolicyValue::Word(w) | PolicyValue::Waived { word: w, .. } => w.as_str().to_owned(),
            PolicyValue::Int(n) => n.to_string(),
        };
        if !matches!(mode.as_str(), "pull_down" | "analog") {
            return Err(Unsup::new(
                mode.clone(),
                span,
                format!("`pins.unused: {mode}`; the modes are `pull_down` and `analog`"),
            )
            .into());
        }
    }
    Ok(())
}

/// The key of one entry is one of 27.5, and its value is no unwaived relaxation of a std entry.
fn check_entry(rd: &mut Rd<'_>, key: &str, pv: &PolicyValue, span: Span) -> R<()> {
    if DELETED.contains(&key) {
        return Err(rd.user_note(
            "Q10321",
            span,
            format!("`{key}` is a deleted policy entry (quartzite 27.5); delete the line"),
        ));
    }
    let std = STD_POLICY.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let Some(std) = std else {
        return check_program_value(key, pv, span);
    };
    if LIMITS.contains(&key) {
        return match pv {
            PolicyValue::Int(_) => Ok(()),
            _ => Err(Unsup::new(
                key,
                span,
                format!("a `{key}` that is not an integer; it is a limit, written as a count"),
            )
            .into()),
        };
    }
    let (word, waived) = match pv {
        PolicyValue::Word(w) => (w.as_str().to_owned(), false),
        PolicyValue::Waived { word, .. } => (word.as_str().to_owned(), true),
        PolicyValue::Int(n) => (n.to_string(), false),
    };
    let StdValue::Word(std_word) = std else {
        return Ok(());
    };
    if key.starts_with("lint.") {
        let rank = |w: &str| ["off", "report", "error"].iter().position(|x| *x == w);
        if word == "warn" {
            return Err(rd.user_note(
                "Q10323",
                span,
                format!("`{key}: warn`: there is no warning channel; write `report`"),
            ));
        }
        let Some(r) = rank(&word) else {
            return Err(Unsup::new(
                word.clone(),
                span,
                format!("the lint level `{word}`; the levels are `off`, `report` and `error`"),
            )
            .into());
        };
        if r >= rank(std_word).unwrap_or(0) {
            return Ok(()); // raising a lint level is free (27.5)
        }
    } else if word == std_word {
        if waived {
            return Err(Unsup::new(
                key,
                span,
                format!(
                    "a waiver on `{key}: {word}`, its std value, which relaxes nothing; delete \
                     `assumed(..)`"
                ),
            )
            .into());
        }
        return Ok(());
    }
    if waived {
        return Ok(()); // a relaxed std entry is a counted clause waiver (27.5)
    }
    Err(rd.user_note(
        "Q17203",
        span,
        format!(
            "`{key}: {word}` relaxes the std value `{std_word}`; write `{key}: {word} \
             assumed(because: \"..\", expires: \"<yyyy-mm-dd>\")`, which counts against `waivers`"
        ),
    ))
}

/// `M00128 policy_exceeds_workspace` at an entry that loosens a ceiling past the workspace's
/// (lithos 10.2 Policy homes and precedence; decisions N14-L356, N14-L438).
fn under_ceiling(rd: &mut Rd<'_>, key: &str, pv: &PolicyValue, span: Span) -> R<()> {
    let Some(c) = rd.ceilings.as_ref() else {
        return Ok(());
    };
    let (ceiling, floor) = match key {
        "waivers" => (c.waivers, false),
        "dep_waivers" => (c.dep_waivers, false),
        "retire_waivers" => (c.retire_waivers, false),
        "min_serials" => (c.min_serials, true),
        "retire_age_report" => (c.retire_age_report_days, false),
        _ => return Ok(()),
    };
    let days = key == "retire_age_report";
    let written = match pv {
        PolicyValue::Int(n) if !days => Some(*n),
        PolicyValue::Word(w) if days => w.as_str().strip_suffix('d').and_then(|d| d.parse().ok()),
        _ => None,
    };
    let Some(written) = written else {
        let form = if days {
            "a number of days, as `90d`"
        } else {
            "an integer"
        };
        return Err(Unsup::new(
            key,
            span,
            format!("a `{key}` that is not {form}, the form its ceiling is compared in"),
        )
        .into());
    };
    let past = if floor {
        written < ceiling
    } else {
        written > ceiling
    };
    if past {
        let (source, limit, line) = if days {
            (
                format!("{written}d"),
                format!("\"{ceiling}d\""),
                format!("{key} = \"{written}d\""),
            )
        } else {
            (
                written.to_string(),
                ceiling.to_string(),
                format!("{key} = {written}"),
            )
        };
        rd.user_note(
            "M00128",
            span,
            format!("`{key}: {source}` loosens the workspace ceiling `{key} = {limit}`"),
        );
        if let Some(d) = rd.diags.pop() {
            rd.diags.push(d.fixit(regolith_diag::FixIt {
                text: format!(
                    "tighten the value here, or write `{line}` under `[policy]` in lithos.toml"
                ),
                replace: None,
            }));
        }
    }
    Ok(())
}

/// `<dotted key>: <value>` of a record entry.
pub(super) fn keyed(rd: &Rd<'_>, ets: &[Tt<'_>]) -> R<(String, Val)> {
    const ENTRY: &str = "a record entry `<key>: <value>`";
    let mut key = String::new();
    let mut i = 0;
    loop {
        let Some(w) = ets.get(i).and_then(|t| word(t, rd.src)) else {
            return Err(unsupported_at(&ets[i.min(ets.len())..], rd.src, ENTRY).into());
        };
        key.push_str(w);
        i += 1;
        if ets.get(i).is_some_and(|t| is_punct(t, rd.src, ".")) {
            key.push('.');
            i += 1;
        } else {
            break;
        }
    }
    if !ets.get(i).is_some_and(|t| is_punct(t, rd.src, ":")) {
        return Err(unsupported_at(&ets[i.min(ets.len())..], rd.src, ENTRY).into());
    }
    Ok((key, value(&ets[i + 1..], rd.src)?))
}

fn entry_value(rd: &mut Rd<'_>, v: &Val) -> R<PolicyValue> {
    const POLICY_VALUE: &str = "a policy value: a word, an integer, a quantity or `<word> assumed(because: .., expires: ..)`";
    match &v.v {
        V::Word(w) => Ok(PolicyValue::Word(Symbol::new(w.clone()))),
        V::Int(n) => Ok(PolicyValue::Int(*n)),
        V::Qty(t) => Ok(PolicyValue::Word(Symbol::new(t.clone()))),
        V::Suffixed(w, call) => {
            let V::Call(f, args) = &call.v else {
                return Err(rd.unsupported_val_as(call, POLICY_VALUE).into());
            };
            if f != &["assumed"] {
                return Err(rd.unsupported_val_as(call, POLICY_VALUE).into());
            }
            let mut because = None;
            let mut expires = None;
            for a in args {
                match (a.name.as_deref(), &a.val.v) {
                    (Some("because"), V::Str(s)) if because.is_none() => because = Some(s.clone()),
                    (Some("expires"), V::Str(s)) if expires.is_none() => expires = Some(s.clone()),
                    (Some(n), _) => {
                        return Err(Unsup::new(
                            n,
                            a.val.span,
                            format!(
                                "the waiver argument `{n}:` written this way; this toolchain \
                                 reads `because: \"..\"` and `expires: \"..\"`, once each"
                            ),
                        )
                        .into());
                    }
                    (None, _) => {
                        return Err(rd
                            .unsupported_val_as(&a.val, "named waiver arguments only (no slug)")
                            .into());
                    }
                }
            }
            match (because, expires) {
                (Some(b), _) if b.trim().is_empty() => Err(rd.user_note(
                    "Q10207",
                    call.span,
                    "`because:` is empty; say why the waiver holds".to_owned(),
                )),
                (None, _) => Err(rd.user_note(
                    "Q10207",
                    call.span,
                    "`because:` is missing; write `because: \"..\"`".to_owned(),
                )),
                (Some(_), None) => Err(rd.user_note(
                    "Q10211",
                    call.span,
                    "`expires:` is missing; write `expires: \"<yyyy-mm-dd>\"`".to_owned(),
                )),
                (Some(_), Some(expires)) if !is_date(&expires) => Err(rd.user_note(
                    "Q10211",
                    call.span,
                    format!(
                        "`expires: \"{expires}\"` is not a date; write `expires: \"<yyyy-mm-dd>\"`"
                    ),
                )),
                (Some(because), Some(expires)) => Ok(PolicyValue::Waived {
                    word: Symbol::new(w.clone()),
                    because,
                    expires,
                }),
            }
        }
        _ => Err(rd.unsupported_val_as(v, POLICY_VALUE).into()),
    }
}

/// Whether `s` is a calendar date written `YYYY-MM-DD` (lithos 3.6, N14-L437).
fn is_date(text: &str) -> bool {
    let shaped = text.len() == 10
        && text.bytes().enumerate().all(|(at, c)| match at {
            4 | 7 => c == b'-',
            _ => c.is_ascii_digit(),
        });
    if !shaped {
        return false;
    }
    let number = |from: usize, to: usize| text[from..to].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// The MCU pins the board lists `nc` with no `unused` line of its own: what the program's
/// `pins.unused` configures (16.2; N14-Q150, N14-Q195).
fn open_pins<'b>(rd: &Rd<'b>) -> &'b [Symbol] {
    if rd.board.unused().is_some() {
        &[]
    } else {
        rd.board.unconnected()
    }
}

/// `pins.unused: pull_down` with a pin to configure: startup does not write it yet.
pub(super) fn unbuilt(rd: &Rd<'_>, p: &crate::types::Policy) -> Option<crate::types::Refusal> {
    (word_of(p, "pins.unused") == Some("pull_down") && !open_pins(rd).is_empty()).then(|| {
        crate::types::Refusal {
            form: "pins.unused".to_owned(),
            span: p.span.clone(),
            what: "`pins.unused: pull_down` over unconnected MCU pins is not built; write \
                   `analog`, their reset mode"
                .to_owned(),
        }
    })
}

/// The word a policy holds for `key`, if any.
pub(super) fn word_of<'p>(p: &'p crate::types::Policy, key: &str) -> Option<&'p str> {
    p.entries
        .iter()
        .find(|e| e.key.as_str() == key)
        .and_then(|e| match &e.value {
            PolicyValue::Word(w) | PolicyValue::Waived { word: w, .. } => Some(w.as_str()),
            PolicyValue::Int(_) => None,
        })
}

/// `Q07119 fact_revision_id_missing` (16.2): `startup.identity: check` over a board that states an
/// identity needs the part's `revision_id` (readable or `unreadable`) and, for a strap read, its
/// `input_settle`.
fn fact_gaps(rd: &mut Rd<'_>, span: &regolith_diag::Span) {
    use regolith_diag::{Code, Diagnostic};
    let Some(src) = rd.board.identity() else {
        return;
    };
    let mut missing = Vec::new();
    if rd.facts.revision_id().is_none() {
        missing.push("revision id register");
    }
    if matches!(src, crate::board::Identity::Strap { .. }) && rd.facts.input_settle().is_none() {
        missing.push("input_settle");
    }
    let part = rd.facts.part().to_string();
    for what in missing {
        let code: Code = "Q07119".parse().expect("a registered literal code");
        rd.diags.push(
            Diagnostic::new(code)
                .span(span.clone())
                .arg("revision id register \\| input_settle", what.to_owned())
                .arg("part", part.clone()),
        );
    }
}

/// `Q07216 decision_startup_identity_missing` (16.2): `startup.identity` is `check` over a board
/// that states an identity, or `unchecked assumed(..)`; and `R26344 waiver_ceiling_exceeded`:
/// the counted waivers are at most `waivers` (0 unless written; 27.4, CANON K10). Both at the
/// policy item, which carries no entry spans.
pub(super) fn decisions(rd: &mut Rd<'_>, p: &Policy) {
    let span = p.span.clone();
    let open = open_pins(rd);
    if !open.is_empty() && word_of(p, "pins.unused").is_none() {
        let pins: Vec<&str> = open.iter().map(Symbol::as_str).collect();
        rd.diag_at(
            "Q07104",
            span.clone(),
            format!(
                "the board lists {} unconnected; write the policy entry `pins.unused: pull_down` \
                 or `pins.unused: analog`",
                pins.join(", ")
            ),
        );
    }
    let identity = p
        .entries
        .iter()
        .find(|e| e.key.as_str() == "startup.identity");
    let fix = "write `startup.identity: check` where the board states a `strap` or `otp` \
               identity, else `startup.identity: unchecked assumed(because: \"..\", expires: \
               \"<yyyy-mm-dd>\")`";
    let finding = match identity.map(|e| &e.value) {
        None => Some(format!("`startup.identity` is not decided; {fix}")),
        Some(PolicyValue::Word(w)) if w.as_str() == "check" => (!rd.board.has_identity())
            .then(|| format!("`startup.identity: check` over a board with no identity; {fix}")),
        Some(PolicyValue::Waived { word, .. }) if word.as_str() == "unchecked" => None,
        Some(PolicyValue::Word(w)) if w.as_str() == "unchecked" => Some(format!(
            "`startup.identity: unchecked` is a waiver and needs `assumed(..)`; {fix}"
        )),
        Some(_) => Some(format!(
            "`startup.identity` has a value that is no decision; {fix}"
        )),
    };
    if let Some(note) = finding {
        rd.diag_at("Q07216", span.clone(), note);
    }
    if matches!(identity.map(|e| &e.value), Some(PolicyValue::Word(w)) if w.as_str() == "check") {
        fact_gaps(rd, &span);
    }
    // The file's own ceiling, else the workspace's (10.2), else 0.
    let written = p
        .entries
        .iter()
        .find(|e| e.key.as_str() == "waivers")
        .and_then(|e| match e.value {
            PolicyValue::Int(n) => Some(n),
            _ => None,
        });
    let workspace = rd.ceilings.as_ref().map(|c| c.waivers);
    let ceiling = written.or(workspace).unwrap_or(0);
    let home = if written.is_none() && workspace.is_some() {
        "under `[policy]` in lithos.toml"
    } else {
        "in the policy"
    };
    if u64::from(p.waivers) > ceiling {
        rd.diag_at(
            "R26344",
            span,
            format!(
                "{} counted waiver{} and the ceiling is `waivers: {ceiling}`; raise `waivers` \
                 {home} or remove a waiver",
                p.waivers,
                if p.waivers == 1 { "" } else { "s" }
            ),
        );
    }
}
