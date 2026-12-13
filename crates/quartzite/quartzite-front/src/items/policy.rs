//! The `policy` item (quartzite 27.5): `..std.policy`, dotted keys, a word, an integer, and
//! `<word> assumed(because: "..", expires: "..")`, one counted waiver (27.4).

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::{R, Rd, Stop, Tt, V, Val, entry_trees, is_punct, unsupported_at, value, word};
use crate::types::{FrontDefect, Policy, PolicyEntry, PolicyValue};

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
        return Err(unsupported_at(ts.get(1..).unwrap_or_default(), rd.src, "policy").into());
    };
    let mut entries: Vec<PolicyEntry> = Vec::new();
    let mut waivers = 0u32;
    let mut user = false;
    for e in block.entries() {
        let ets = entry_trees(e, rd.src);
        if ets.first().is_some_and(|t| is_punct(t, rd.src, "..")) {
            let v = value(&ets, rd.src)?;
            if v.v != V::Spread(vec!["std".to_owned(), "policy".to_owned()]) {
                return Err(rd.unsupported_val(&v).into());
            }
            if !entries.is_empty() {
                return Err(
                    FrontDefect::Unsupported("..std.policy after an entry".to_owned()).into(),
                );
            }
            entries = std_entries();
            continue;
        }
        let (key, v) = keyed(rd, &ets)?;
        let pv = match entry_value(rd, &v) {
            Ok(pv) => pv,
            Err(Stop::User) => {
                user = true;
                continue;
            }
            Err(d) => return Err(d),
        };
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
                return Err(
                    FrontDefect::Unsupported(format!("policy key {key} written twice")).into(),
                );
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

/// `<dotted key>: <value>` of a record entry.
pub(super) fn keyed(rd: &Rd<'_>, ets: &[Tt<'_>]) -> R<(String, Val)> {
    let mut key = String::new();
    let mut i = 0;
    loop {
        let Some(w) = ets.get(i).and_then(|t| word(t, rd.src)) else {
            return Err(unsupported_at(&ets[i.min(ets.len())..], rd.src, "record entry").into());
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
        return Err(unsupported_at(&ets[i.min(ets.len())..], rd.src, "record entry").into());
    }
    Ok((key, value(&ets[i + 1..], rd.src)?))
}

fn entry_value(rd: &mut Rd<'_>, v: &Val) -> R<PolicyValue> {
    match &v.v {
        V::Word(w) => Ok(PolicyValue::Word(Symbol::new(w.clone()))),
        V::Int(n) => Ok(PolicyValue::Int(*n)),
        V::Qty(t) => Ok(PolicyValue::Word(Symbol::new(t.clone()))),
        V::Suffixed(w, call) => {
            let V::Call(f, args) = &call.v else {
                return Err(rd.unsupported_val(call).into());
            };
            if f != &["assumed"] {
                return Err(FrontDefect::Unsupported(f.join(".")).into());
            }
            let mut because = None;
            let mut expires = None;
            for a in args {
                match (a.name.as_deref(), &a.val.v) {
                    (Some("because"), V::Str(s)) if because.is_none() => because = Some(s.clone()),
                    (Some("expires"), V::Str(s)) if expires.is_none() => expires = Some(s.clone()),
                    (Some(n), _) => {
                        return Err(FrontDefect::Unsupported(format!("assumed({n}: ..)")).into());
                    }
                    (None, _) => return Err(rd.unsupported_val(&a.val).into()),
                }
            }
            match (because, expires) {
                (Some(because), Some(expires)) => Ok(PolicyValue::Waived {
                    word: Symbol::new(w.clone()),
                    because,
                    expires,
                }),
                _ => Err(FrontDefect::Unsupported(
                    "assumed without because and expires".to_owned(),
                )
                .into()),
            }
        }
        _ => Err(rd.unsupported_val(v).into()),
    }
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
