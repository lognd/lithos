//! The `runtime` item (quartzite 20.4, N14-Q187): each value resolved against the fact base
//! (the row of its key in `std.facts@1`). A retired spelling is `R10214 spelling_retired`
//! (N14-Q251).

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::policy::keyed;
use super::{
    Kind, R, Rd, Stop, Tt, Unsup, V, Val, entry_trees, is_punct, unsupported_at, value, word,
};
use crate::types::{Fpu, Init, Panic, Runtime, Tick, Timing};

/// Read `runtime { .. }`.
pub(super) fn read(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Runtime> {
    let [_, Tt::Block(block)] = ts else {
        return Err(unsupported_at(
            ts.get(1..).unwrap_or_default(),
            rd.src,
            "`runtime { <key>: <value>, .. }`",
        )
        .into());
    };
    let mut rt = Runtime {
        tick: None,
        dispatch: Vec::new(),
        budget_timer: None,
        stack: None,
        frames: None,
        init: Vec::new(),
        vectors: None,
        cache: None,
        idle: None,
        fpu: None,
        panic: None,
        timing: None,
        span: rd.span(span),
    };
    let mut seen: Vec<String> = Vec::new();
    let mut user = false;
    for (i, e) in block.entries().enumerate() {
        let ets = entry_trees(e, rd.src);
        if ets.first().is_some_and(|t| is_punct(t, rd.src, "..")) {
            spread(rd, &ets, i, &mut rt)?;
            continue;
        }
        if let Some(r) = retired(rd, &ets, e.span) {
            user = true;
            if let Stop::Defect(d) = r {
                return Err(Stop::Defect(d));
            }
            continue;
        }
        let (key, v) = keyed(rd, &ets)?;
        if seen.contains(&key) {
            return Err(Unsup::new(
                key.clone(),
                e.span,
                format!("the runtime key `{key}` written twice; write each key once"),
            )
            .into());
        }
        seen.push(key.clone());
        match entry(rd, &key, &v, &mut rt) {
            Ok(()) => {}
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    if user {
        return Err(Stop::User);
    }
    Ok(rt)
}

/// `..board.runtime`, first in the record: the part's `runtime_default`.
fn spread(rd: &mut Rd<'_>, ets: &[Tt<'_>], i: usize, rt: &mut Runtime) -> R<()> {
    let v = value(ets, rd.src)?;
    let V::Spread(segs) = &v.v else {
        return Err(rd
            .unsupported_val_as(&v, "the spread `..board.runtime` only")
            .into());
    };
    let rest = rd.board_path(segs, v.span)?;
    if rest != ["runtime"] || i != 0 {
        return Err(Unsup::new(
            "..",
            v.span,
            format!(
                "the spread `..{}`; this toolchain reads `..board.runtime`, first in the record",
                segs.join(".")
            ),
        )
        .into());
    }
    let Some(def) = rd.facts.runtime_default() else {
        return Err(rd.unresolved(&segs.join("."), v.span));
    };
    let span = rt.span.clone();
    *rt = def.clone();
    rt.span = span;
    Ok(())
}

/// The retired `tick:` and `init:` spellings of lithos 3.A (N14-Q187).
fn retired(rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> Option<Stop> {
    let key = ets.first().and_then(|t| word(t, rd.src))?;
    if !ets.get(1).is_some_and(|t| is_punct(t, rd.src, ":")) {
        return None;
    }
    let body = &ets[2..];
    let words: Vec<&str> = body.iter().filter_map(|t| word(t, rd.src)).collect();
    let (old, new) = match key {
        "tick"
            if body.len() > 1
                && !matches!(body, [_, Tt::Group(..)])
                && words.iter().any(|w| matches!(*w, "periodic" | "busy")) =>
        {
            (
                "tick: board.t at f periodic",
                "tick: periodic(board.t, at: f)",
            )
        }
        "init"
            if body.len() > 2 && words.first().is_some_and(|w| matches!(*w, "zero" | "copy")) =>
        {
            (
                "init: zero(.bss) copy(.data from flash)",
                "init: [zero(.bss), copy(.data, from: flash)]",
            )
        }
        _ => return None,
    };
    // The fix-it is the new spelling of the entry as written (finding E8/W5 of ~04Y1TJR).
    let text = match (body.first(), body.last()) {
        (Some(f), Some(l)) => rd
            .src
            .get(f.span().start as usize..l.span().end as usize)
            .unwrap_or_default(),
        _ => "",
    };
    let fix = respell(key, text).unwrap_or_else(|| new.to_owned());
    let stop = rd.user(
        "R10214",
        span,
        &[
            ("old", old.to_owned()),
            ("id", "N14-Q187".to_owned()),
            ("new", new.to_owned()),
        ],
    );
    if let Some(d) = rd.diags.pop() {
        rd.diags.push(
            d.fixit(regolith_diag::FixIt {
                text: format!("{key}: {fix}"),
                replace: None,
            })
            .note(format!(
                "`{key}: {text}` is the clause form of an earlier edition (lithos 3.A, N14-Q187)"
            )),
        );
    }
    Some(stop)
}

/// The record spelling of a retired `tick:` or `init:` value as written: `board.tim6 at 1kHz
/// periodic` is `periodic(board.tim6, at: 1kHz)`; `zero(.bss) copy(.data from flash)` is
/// `[zero(.bss), copy(.data, from: flash)]`.
fn respell(key: &str, text: &str) -> Option<String> {
    let w: Vec<&str> = text.split_whitespace().collect();
    match key {
        "tick" => {
            let at = w.iter().position(|x| *x == "at")?;
            let policy = *w.last()?;
            if at == 0 || at + 2 != w.len() - 1 || !matches!(policy, "periodic" | "busy") {
                return None;
            }
            Some(format!(
                "{policy}({}, at: {})",
                w[..at].join(" "),
                w[at + 1]
            ))
        }
        "init" => {
            let joined = w.join(" ").replace(" from ", ", from: ");
            let steps: Vec<String> = joined
                .split(") ")
                .map(|x| x.trim_end_matches(')').to_owned() + ")")
                .collect();
            Some(format!("[{}]", steps.join(", ")))
        }
        _ => None,
    }
}

fn entry(rd: &mut Rd<'_>, key: &str, v: &Val, rt: &mut Runtime) -> R<()> {
    match key {
        "tick" => rt.tick = Some(tick(rd, v)?),
        "dispatch" => rt.dispatch = dispatch(rd, v)?,
        "budget_timer" => rt.budget_timer = Some(rd.peripheral(v)?),
        "stack" => rt.stack = Some(stack(rd, v)?),
        "frames" => rt.frames = Some(frames(rd, v)?),
        "init" => rt.init = init(rd, v)?,
        "vectors" => rt.vectors = Some(vectors(rd, v)?),
        "cache" => rt.cache = Some(cache(rd, v)?),
        "idle" => {
            let V::Word(w) = &v.v else {
                return Err(rd
                    .unsupported_val_as(v, "an idle word of the architecture (`wfi`)")
                    .into());
            };
            let found = rd
                .facts
                .arch()
                .idle
                .iter()
                .find(|(n, _)| n.as_str() == w)
                .map(|(_, m)| *m);
            rt.idle = Some(found.ok_or_else(|| rd.unresolved(w, v.span))?);
        }
        "fpu" => match &v.v {
            V::Call(f, args) if f == &["save_in_isr"] => match args.as_slice() {
                [a] if a.name.is_none() => {
                    rt.fpu = Some(Fpu {
                        save_in_isr: boolean(rd, &a.val)?,
                    });
                }
                _ => return Err(rd.unsupported_val_as(v, "`save_in_isr(<bool>)`").into()),
            },
            _ => return Err(rd.unsupported_val_as(v, "`save_in_isr(<bool>)`").into()),
        },
        "panic" => {
            rt.panic = Some(match &v.v {
                V::Call(f, args) if f == &["reset_after"] => match args.as_slice() {
                    [a] if a.name.is_none() && a.val.v == V::Word("blackbox".to_owned()) => {
                        Panic::ResetAfterBlackbox
                    }
                    _ => return Err(rd.unsupported_val_as(v, PANIC).into()),
                },
                V::Word(w) if w == "reset_system" => Panic::ResetSystem,
                // The generated panic path waits for the watchdog's reset (29.5.5); a halt that
                // a running watchdog resets is not a halt.
                V::Word(w) if w == "halt" => {
                    return Err(Unsup::new(
                        "halt",
                        v.span,
                        "`panic: halt`: the generated panic path drives the safe levels and waits \
                         for the watchdog's reset; write `reset_system` or `reset_after(blackbox)`",
                    )
                    .into());
                }
                _ => return Err(rd.unsupported_val_as(v, PANIC).into()),
            });
        }
        "timing" => match &v.v {
            V::Word(w) if w == "measured" => rt.timing = Some(Timing::Measured),
            _ => return Err(rd.unsupported_val_as(v, "`measured`").into()),
        },
        other => {
            return Err(Unsup::new(
                other,
                v.span,
                format!(
                    "the runtime key `{other}`; this toolchain reads `tick`, `dispatch`, \
                     `budget_timer`, `stack`, `frames`, `init`, `vectors`, `cache`, `idle`, \
                     `fpu`, `panic` and `timing`"
                ),
            )
            .into());
        }
    }
    Ok(())
}

/// The `panic:` values of this toolchain, for a message.
const PANIC: &str = "`reset_after(blackbox)` or `reset_system`";

/// `true` or `false`.
pub(super) fn boolean(rd: &Rd<'_>, v: &Val) -> R<bool> {
    match &v.v {
        V::Word(w) if w == "true" => Ok(true),
        V::Word(w) if w == "false" => Ok(false),
        _ => Err(rd.unsupported_val_as(v, "`true` or `false`").into()),
    }
}

/// `periodic(board.<timer>, at: <freq>)`.
fn tick(rd: &mut Rd<'_>, v: &Val) -> R<Tick> {
    const TICK: &str = "`periodic(board.<timer>, at: <frequency>)`";
    let V::Call(f, args) = &v.v else {
        return Err(rd.unsupported_val_as(v, TICK).into());
    };
    if f != &["periodic"] {
        return Err(rd.unsupported_val_as(v, TICK).into());
    }
    match args.as_slice() {
        [t, at] if t.name.is_none() && at.name.as_deref() == Some("at") => {
            let timer = rd.peripheral(&t.val);
            let hz = rd.qty(&at.val, Kind::Freq);
            Ok(Tick {
                timer: timer?,
                hz: hz?,
            })
        }
        _ => Err(rd.unsupported_val_as(v, TICK).into()),
    }
}

/// `[board.<vector>, board.spare(<k>), ..]`.
fn dispatch(rd: &mut Rd<'_>, v: &Val) -> R<Vec<Symbol>> {
    const DISPATCH: &str = "a list of `board.<vector>` and `board.spare(<k>)`";
    let V::List(items) = &v.v else {
        return Err(rd.unsupported_val_as(v, DISPATCH).into());
    };
    let mut out = Vec::new();
    let mut user = false;
    for it in items {
        let name = match &it.v {
            V::Path(_) => rd.board_name(it),
            V::Call(segs, args) => {
                let segs = segs.clone();
                match (rd.board_path(&segs, it.span), args.as_slice()) {
                    (Ok([f]), [a]) if a.name.is_none() => match a.val.v {
                        V::Int(k) => Ok(Symbol::new(format!("{f}({k})"))),
                        _ => return Err(rd.unsupported_val_as(&a.val, DISPATCH).into()),
                    },
                    (Ok(_), _) => return Err(rd.unsupported_val_as(it, DISPATCH).into()),
                    (Err(e), _) => Err(e),
                }
            }
            _ => return Err(rd.unsupported_val_as(it, DISPATCH).into()),
        };
        match name {
            Ok(n) if rd.facts.vector(&n).is_some() => out.push(n),
            Ok(_) => {
                let text = it.span.text(rd.src).to_owned();
                rd.unresolved(&text, it.span);
                user = true;
            }
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    if user { Err(Stop::User) } else { Ok(out) }
}

/// The region named by `board.<region>`.
fn region(rd: &mut Rd<'_>, segs: &[String], span: Span) -> R<Symbol> {
    let name = Symbol::new(segs[0].clone());
    if rd.facts.region(&name).is_some() {
        Ok(name)
    } else {
        let alias = rd.alias.clone().unwrap_or_default();
        Err(rd.unresolved(&format!("{alias}.{name}"), span))
    }
}

/// `board.<region>[<lo>..<hi>]`.
fn stack(rd: &mut Rd<'_>, v: &Val) -> R<(Symbol, u64, u64)> {
    let V::Index(segs, lo, hi) = &v.v else {
        return Err(rd
            .unsupported_val_as(v, "`board.<region>[<lo>..<hi>]`")
            .into());
    };
    let rest = rd.board_path(segs, v.span)?.to_vec();
    if rest.len() != 1 {
        return Err(rd.unresolved(&segs.join("."), v.span));
    }
    Ok((region(rd, &rest, v.span)?, *lo, *hi))
}

/// `board.<region>.static`.
fn frames(rd: &mut Rd<'_>, v: &Val) -> R<Symbol> {
    let V::Path(segs) = &v.v else {
        return Err(rd.unsupported_val_as(v, "`board.<region>.static`").into());
    };
    let rest = rd.board_path(segs, v.span)?.to_vec();
    match rest.as_slice() {
        [_, s] if s == "static" => region(rd, &rest, v.span),
        _ => Err(rd.unresolved(&segs.join("."), v.span)),
    }
}

/// `[zero(.<kind>), copy(.<kind>, from: <region>)]`.
fn init(rd: &mut Rd<'_>, v: &Val) -> R<Vec<Init>> {
    const INIT: &str = "`[zero(.<kind>), copy(.<kind>, from: <region>)]`";
    let V::List(items) = &v.v else {
        return Err(rd.unsupported_val_as(v, INIT).into());
    };
    let mut out = Vec::new();
    for it in items {
        let V::Call(f, args) = &it.v else {
            return Err(rd.unsupported_val_as(it, INIT).into());
        };
        match (f.as_slice(), args.as_slice()) {
            ([head], [a]) if head == "zero" && a.name.is_none() => match &a.val.v {
                V::Dot(k) => out.push(Init::Zero {
                    kind: Symbol::new(k.clone()),
                }),
                _ => return Err(rd.unsupported_val_as(&a.val, INIT).into()),
            },
            ([head], [kind_arg, from_arg])
                if head == "copy"
                    && kind_arg.name.is_none()
                    && from_arg.name.as_deref() == Some("from") =>
            {
                let (V::Dot(kind), V::Word(region)) = (&kind_arg.val.v, &from_arg.val.v) else {
                    return Err(rd.unsupported_val_as(it, INIT).into());
                };
                let from = Symbol::new(region.clone());
                if rd.facts.region(&from).is_none() {
                    return Err(rd.unresolved(region, from_arg.val.span));
                }
                out.push(Init::Copy {
                    kind: Symbol::new(kind.clone()),
                    from,
                });
            }
            _ => return Err(rd.unsupported_val_as(it, INIT).into()),
        }
    }
    Ok(out)
}

/// `board.image.<slot>`.
fn vectors(rd: &mut Rd<'_>, v: &Val) -> R<Symbol> {
    let V::Path(segs) = &v.v else {
        return Err(rd.unsupported_val_as(v, "`board.image.<slot>`").into());
    };
    let rest = rd.board_path(segs, v.span)?.to_vec();
    match rest.as_slice() {
        [i, slot] if i == "image" && rd.facts.image(&Symbol::new(slot.clone())).is_some() => {
            Ok(Symbol::new(slot.clone()))
        }
        _ => Err(rd.unresolved(&segs.join("."), v.span)),
    }
}

/// `[<cache>, ..]`, names of the part's `caches`; `none` is the empty list (20.4).
fn cache(rd: &mut Rd<'_>, v: &Val) -> R<Vec<Symbol>> {
    const CACHE: &str = "`[<cache>, ..]` or `none`";
    if matches!(&v.v, V::Word(w) if w == "none") {
        return Ok(Vec::new());
    }
    let V::List(items) = &v.v else {
        return Err(rd.unsupported_val_as(v, CACHE).into());
    };
    let mut out = Vec::new();
    let mut user = false;
    for it in items {
        let V::Word(w) = &it.v else {
            return Err(rd.unsupported_val_as(it, CACHE).into());
        };
        let s = Symbol::new(w.clone());
        if rd.facts.cache(&s).is_some() {
            out.push(s);
        } else {
            rd.unresolved(w, it.span);
            user = true;
        }
    }
    if user { Err(Stop::User) } else { Ok(out) }
}
