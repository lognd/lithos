//! The claim items of a program (quartzite 35; CANON K34): `unmodelled <set> { .. }` at the top
//! level and in a task body, `require`, `progress` and `variant`. They are read, checked for form
//! and carried in [`crate::Items`]; no stage lowers them yet, and their observables are not
//! resolved against a plant (decision D7: names resolve only when a `Plant@1` carry is present).
//! A malformed form is `R10201 syntax_unexpected`.

use regolith_diag::Symbol;
use regolith_num::Exact;
use regolith_syntax::{Delim, Span};

use super::tree::split_commas;
use super::{Kind, R, Rd, Stop, Tt, Unsup, entry_trees, is_punct, unit_of, value, word};
use crate::types::{
    Band, BenchScope, Progress, Require, Retire, Term, TermKind, TermSource, UnmodelledSet, Variant,
};

/// The source text of the trees `ts`, whitespace runs collapsed to one space.
fn text(rd: &Rd<'_>, ts: &[Tt<'_>]) -> String {
    let (Some(a), Some(b)) = (ts.first(), ts.last()) else {
        return String::new();
    };
    Span::new(a.span().start, b.span().end)
        .text(rd.src)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The source text of `ts` with no whitespace at all (a reference such as `cuprite:esc_a.limit`).
fn compact(rd: &Rd<'_>, ts: &[Tt<'_>]) -> String {
    text(rd, ts).split_whitespace().collect()
}

/// `R10201 syntax_unexpected` for a claim of the wrong shape.
fn bad(rd: &mut Rd<'_>, at: Span, note: impl Into<String>) -> Stop {
    rd.user_note("R10201", at, note.into())
}

/// The span of `ts`, or `fallback` for an empty list.
fn span_of(ts: &[Tt<'_>], fallback: Span) -> Span {
    // frob:accept DUP002 because="the first-to-last span of a slice is the same few tokens in the syntax readers; drop when frob ~ZQQAAW6 ships"
    match (ts.first(), ts.last()) {
        (Some(a), Some(b)) => Span::new(a.span().start, b.span().end),
        _ => fallback,
    }
}

/// `unmodelled <set> { <term>, .. }`; `owner` is the task of a set written in a task body.
pub(super) fn read_set(
    rd: &mut Rd<'_>,
    ts: &[Tt<'_>],
    span: Span,
    owner: Option<Symbol>,
) -> R<UnmodelledSet> {
    const SHAPE: &str = "`unmodelled <set> { <term>: <kind> on <observable> = <band> \
                         source(..) retire: <level>, <term> = <path>, .. }`";
    let [_, n, Tt::Block(block)] = ts else {
        let at = span_of(ts.get(1..).unwrap_or_default(), span);
        return Err(bad(rd, at, format!("expected {SHAPE}")));
    };
    let Some(name) = word(n, rd.src) else {
        return Err(bad(rd, n.span(), format!("expected a set name; {SHAPE}")));
    };
    let mut terms: Vec<Term> = Vec::new();
    let mut user = false;
    for e in block.entries() {
        let ets = entry_trees(e, rd.src);
        if ets.is_empty() {
            continue;
        }
        match read_term(rd, &ets, e.span) {
            Ok(t) => {
                if terms.iter().any(|p| p.name() == t.name()) {
                    let at = ets[0].span();
                    return Err(Unsup::new(
                        t.name().as_str(),
                        at,
                        format!(
                            "the term `{}` declared twice in `{name}`: a term name is unique in \
                             its set",
                            t.name()
                        ),
                    )
                    .into());
                }
                terms.push(t);
            }
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    if user {
        return Err(Stop::User);
    }
    Ok(UnmodelledSet {
        name: Symbol::new(name),
        owner,
        terms,
        span: rd.span(span),
    })
}

/// One term: a declared widening or a cited one.
fn read_term(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Term> {
    let Some(name) = ts.first().and_then(|t| word(t, rd.src)) else {
        return Err(bad(rd, span, "expected a term name"));
    };
    let name = Symbol::new(name);
    match ts.get(1) {
        Some(t) if is_punct(t, rd.src, "=") => cited(rd, name, ts, span),
        Some(t) if is_punct(t, rd.src, ":") => declared(rd, name, ts, span),
        _ => Err(bad(
            rd,
            span,
            format!(
                "expected `{name}: <kind> on <observable> = <band> source(..) retire: <level>` \
                 or `{name} = <path>` after the term name"
            ),
        )),
    }
}

/// `<name> = <path>`: the path's head is the alias of the board (the term is owned by another
/// package, cited and never re-banded).
fn cited(rd: &mut Rd<'_>, name: Symbol, ts: &[Tt<'_>], span: Span) -> R<Term> {
    let rest = &ts[2..];
    let path = path_of(rd, rest);
    let Some(path) = path.filter(|p| p.len() >= 2) else {
        let at = span_of(rest, span);
        return Err(bad(
            rd,
            at,
            "expected a path such as `board.i_a.terms.offset` after `=`",
        ));
    };
    let head = path[0].as_str();
    if rd.alias.as_deref() != Some(head) {
        let at = span_of(rest, span);
        let shown: Vec<&str> = path.iter().map(Symbol::as_str).collect();
        return Err(rd.unresolved(&shown.join("."), at));
    }
    Ok(Term::Cited {
        name,
        path,
        span: rd.span(span),
    })
}

/// `a.b.c` from words and dots; `None` for any other tree.
fn path_of(rd: &Rd<'_>, ts: &[Tt<'_>]) -> Option<Vec<Symbol>> {
    let mut out = Vec::new();
    for (i, t) in ts.iter().enumerate() {
        if i % 2 == 0 {
            out.push(Symbol::new(word(t, rd.src)?));
        } else if !is_punct(t, rd.src, ".") {
            return None;
        }
    }
    (ts.len() % 2 == 1).then_some(out)
}

#[allow(clippy::too_many_lines)] // one pass over the clauses of a term, in order
fn declared(rd: &mut Rd<'_>, name: Symbol, ts: &[Tt<'_>], span: Span) -> R<Term> {
    let shape = format!(
        "`{name}: <kind> on <observable> = <band> source(..) retire: <level>` with a kind of \
         `delay`, `add_out`, `gain`, `param` or `dyn`"
    );
    let kind = match ts.get(2).and_then(|t| word(t, rd.src)) {
        Some("delay") => TermKind::Delay,
        Some("add_out") => TermKind::AddOut,
        Some("gain") => TermKind::Gain,
        Some("param") => TermKind::Param,
        Some("dyn") => TermKind::Dyn,
        _ => {
            let at = ts.get(2).map_or(span, Tt::span);
            return Err(bad(rd, at, format!("expected a term kind; {shape}")));
        }
    };
    let on = ts.get(3).and_then(|t| word(t, rd.src)) == Some("on");
    let obs = ts.get(4).and_then(|t| word(t, rd.src));
    let eq = ts.get(5).is_some_and(|t| is_punct(t, rd.src, "="));
    let (true, Some(obs), true) = (on, obs, eq) else {
        let at = span_of(ts.get(3..).unwrap_or_default(), span);
        return Err(bad(
            rd,
            at,
            format!("expected `on <observable> =`; {shape}"),
        ));
    };
    // `<band> source(..) retire: <level> [corrects ..]`
    let rest = &ts[6..];
    let Some(src_at) = rest.iter().position(|t| word(t, rd.src) == Some("source")) else {
        return Err(bad(
            rd,
            span_of(rest, span),
            format!("`source(..)` is missing; {shape}"),
        ));
    };
    let band = read_band(rd, &rest[..src_at], span)?;
    let after = &rest[src_at + 1..];
    let [Tt::Group(Delim::Paren, src_in, _), r, colon, level @ ..] = after else {
        return Err(bad(
            rd,
            span_of(after, span),
            format!("expected `source(..) retire: <level>`; {shape}"),
        ));
    };
    if word(r, rd.src) != Some("retire") || !is_punct(colon, rd.src, ":") {
        return Err(bad(
            rd,
            r.span(),
            format!("expected `retire: <level>`; {shape}"),
        ));
    }
    let source = source_of(rd, src_in, span)?;
    let (level, corrects) = match level
        .iter()
        .position(|t| word(t, rd.src) == Some("corrects"))
    {
        Some(i) => (&level[..i], Some(text(rd, &level[i + 1..]))),
        None => (level, None),
    };
    let retire = retire_of(rd, level, span)?;
    if let (TermKind::Dyn, Retire::Bench(scope)) = (kind, &retire) {
        bench_on_dyn(rd, scope, span_of(level, span))?;
    }
    check_band(rd, &band, span)?;
    Ok(Term::Declared {
        name,
        kind,
        observable: Symbol::new(obs),
        band,
        source,
        retire,
        corrects,
        span: rd.span(span),
    })
}

/// A `dyn` term retires at `bench(<scope>)` only when the root manifest declares the scope an
/// `article` (`[bench_scopes]`, decision N14-L504). A scope that is undeclared, or declared `rig`,
/// is `R26327 widening_unretirable`: fail closed, a rig closes nothing on the plant (CANON K10).
fn bench_on_dyn(rd: &mut Rd<'_>, scope: &Symbol, at: Span) -> R<()> {
    let declared = rd.ceilings.as_ref().and_then(|c| {
        c.bench_scopes
            .iter()
            .find(|(n, _)| n.as_str() == scope.as_str())
            .map(|(_, s)| *s)
    });
    match declared {
        Some(BenchScope::Article) => Ok(()),
        Some(BenchScope::Rig) => Err(widening_unretirable(
            rd,
            at,
            &format!(
                "a rig closes nothing on the plant: `{scope}` is declared `rig`, and a `dyn` term retires at `bench(<article scope>)` or `identify(..)`"
            ),
        )),
        None => Err(widening_unretirable(
            rd,
            at,
            &format!(
                "bench scope not declared: `{scope}` is not in `[bench_scopes]` of the root `lithos.toml` (write `{scope} = \"article\"` if the bench runs on the real article); a `dyn` term retires at `bench(<article scope>)` or `identify(..)`"
            ),
        )),
    }
}

/// `band(<form>)`, `derived` or `exact`.
fn read_band(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Band> {
    const SHAPE: &str = "a band: `band(lo..=hi)`, `band(+-q)`, `band(<field path>)`, \
                         `band(expr(..))`, `derived` or `exact`";
    match ts {
        [t] if word(t, rd.src) == Some("derived") => return Ok(Band::Derived),
        [t] if word(t, rd.src) == Some("exact") => return Ok(Band::Exact),
        [b, Tt::Group(Delim::Paren, inner, _)] if word(b, rd.src) == Some("band") => {
            let t = text(rd, inner);
            if let Some(q) = t.strip_prefix("+/-").or_else(|| t.strip_prefix("+-")) {
                return Ok(Band::Sym(q.trim().to_owned()));
            }
            if let [e, Tt::Group(Delim::Paren, ex, _)] = inner.as_slice()
                && word(e, rd.src) == Some("expr")
            {
                return Ok(Band::Expr(text(rd, ex)));
            }
            if let Some((lo, hi)) = t.split_once("..=") {
                return Ok(Band::Range(lo.trim().to_owned(), hi.trim().to_owned()));
            }
            if let Some(p) = path_of(rd, inner) {
                return Ok(Band::Field(p));
            }
        }
        _ => {}
    }
    Err(bad(rd, span_of(ts, span), format!("expected {SHAPE}")))
}

/// `source("text")`, `source(proof(ref))` or `source(a.b)`.
fn source_of(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<TermSource> {
    if let [t] = ts
        && let Tt::Tok(k) = t
        && k.text(rd.src).starts_with('"')
    {
        let s = k.text(rd.src);
        return Ok(TermSource::Text(s.trim_matches('"').to_owned()));
    }
    if let [p, Tt::Group(Delim::Paren, inner, _)] = ts
        && word(p, rd.src) == Some("proof")
    {
        return Ok(TermSource::Proof(compact(rd, inner)));
    }
    if let Some(p) = path_of(rd, ts) {
        return Ok(TermSource::Path(p));
    }
    Err(bad(
        rd,
        span_of(ts, span),
        "expected the source as a string, `proof(<ref>)` or a field path",
    ))
}

/// `proof | sim | twin | bench(x) | identify(x) | premise(x) | closed(derived)`.
fn retire_of(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Retire> {
    let arg = |rd: &Rd<'_>, g: &Tt<'_>| match g {
        Tt::Group(Delim::Paren, inner, _) => match inner.as_slice() {
            [w] => word(w, rd.src).map(Symbol::new),
            _ => None,
        },
        _ => None,
    };
    let r = match ts {
        [w] => match word(w, rd.src) {
            Some("proof") => Some(Retire::Proof),
            Some("sim") => Some(Retire::Sim),
            Some("twin") => Some(Retire::Twin),
            Some("never") => {
                let at = w.span();
                return Err(widening_unretirable(
                    rd,
                    at,
                    "`retire: never` retires nothing",
                ));
            }
            _ => None,
        },
        [w, g] => match (word(w, rd.src), arg(rd, g)) {
            (Some("bench"), Some(a)) => Some(Retire::Bench(a)),
            (Some("identify"), Some(a)) => Some(Retire::Identify(a)),
            (Some("premise"), Some(a))
                if matches!(
                    a.as_str(),
                    "destructive" | "one_shot" | "unsafe_to_excite" | "unobservable"
                ) =>
            {
                Some(Retire::Premise(a))
            }
            (Some("closed"), Some(a)) if a.as_str() == "derived" => {
                let at = Span::new(w.span().start, g.span().end);
                return Err(widening_unretirable(
                    rd,
                    at,
                    "`closed(derived)` is written by the compiler, not authored",
                ));
            }
            _ => None,
        },
        _ => None,
    };
    r.ok_or_else(|| {
        bad(
            rd,
            span_of(ts, span),
            "expected a retire level: `proof`, `sim`, `twin`, `bench(<scope>)`, \
             `identify(<scope>)` or `premise(<word>)`",
        )
    })
}

/// `R26327 widening_unretirable`.
fn widening_unretirable(rd: &mut Rd<'_>, at: Span, why: &str) -> Stop {
    rd.user_note(
        "R26327",
        at,
        format!("this term can never be retired: {why}"),
    )
}

/// A zero-width authored band is `R26328 widening_zero`.
fn check_band(rd: &mut Rd<'_>, band: &Band, span: Span) -> R<()> {
    let zero = |s: &str| -> bool {
        let n = &s[..s.len() - unit_of(s).len()];
        Exact::from_decimal(n).is_ok_and(|x| x.is_zero())
    };
    let empty = match band {
        Band::Sym(q) => zero(q),
        Band::Range(lo, hi) => lo == hi || (zero(lo) && zero(hi)),
        _ => false,
    };
    if empty {
        return Err(rd.user_note(
            "R26328",
            span,
            "the band has no width: a term that widens nothing is not a term; write `exact` for a \
             quantity that is known"
                .to_owned(),
        ));
    }
    Ok(())
}

/// `require <name>: <pred> [over ..] [at ..] observe [..] [evidence <e>] [proved_by <ref>]
/// [proves <ref>];`.
pub(super) fn read_require(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Require> {
    const SHAPE: &str = "`require <name>: <predicate> [observe [<name>, ..]] [evidence <name>] \
                         [proves <ref>];`";
    const KEYS: [&str; 6] = ["over", "at", "observe", "evidence", "proved_by", "proves"];
    let ok = ts.get(2).is_some_and(|t| is_punct(t, rd.src, ":"));
    let (Some(name), true) = (ts.get(1).and_then(|t| word(t, rd.src)), ok) else {
        return Err(bad(
            rd,
            span_of(&ts[1..], span),
            format!("expected {SHAPE}"),
        ));
    };
    let body = &ts[3..];
    let key_at = |t: &Tt<'_>| word(t, rd.src).filter(|w| KEYS.contains(w));
    let first = body
        .iter()
        .position(|t| key_at(t).is_some())
        .unwrap_or(body.len());
    if first == 0 {
        return Err(bad(
            rd,
            span_of(body, span),
            format!("`{name}` has no predicate; {SHAPE}"),
        ));
    }
    let pred = text(rd, &body[..first]);
    let mut out = Require {
        name: Symbol::new(name),
        pred,
        over: None,
        at: None,
        observe: Vec::new(),
        evidence: None,
        proved_by: None,
        proves: None,
        span: rd.span(span),
    };
    let mut i = first;
    while i < body.len() {
        let key = key_at(&body[i]).unwrap_or_default();
        let end = body[i + 1..]
            .iter()
            .position(|t| key_at(t).is_some())
            .map_or(body.len(), |p| i + 1 + p);
        let arg = &body[i + 1..end];
        match key {
            "observe" => {
                let [Tt::Group(Delim::Bracket, inner, _)] = arg else {
                    return Err(bad(
                        rd,
                        span_of(arg, body[i].span()),
                        "`observe` takes a list: `observe [<name>, ..]`",
                    ));
                };
                for p in split_commas(inner, rd.src) {
                    match p {
                        [w] if word(w, rd.src).is_some() => {
                            out.observe
                                .push(Symbol::new(word(w, rd.src).unwrap_or_default()));
                        }
                        _ => return Err(bad(rd, span_of(p, span), "expected an observable name")),
                    }
                }
            }
            "evidence" => match arg {
                [w] if word(w, rd.src).is_some() => {
                    out.evidence = Some(Symbol::new(word(w, rd.src).unwrap_or_default()));
                }
                _ => {
                    return Err(bad(
                        rd,
                        span_of(arg, body[i].span()),
                        "`evidence` takes one name",
                    ));
                }
            },
            "over" | "at" | "proved_by" | "proves" if arg.is_empty() => {
                return Err(bad(rd, body[i].span(), format!("`{key}` has no value")));
            }
            "over" => out.over = Some(text(rd, arg)),
            "at" => out.at = Some(text(rd, arg)),
            "proved_by" => out.proved_by = Some(compact(rd, arg)),
            _ => out.proves = Some(compact(rd, arg)),
        }
        i = end;
    }
    Ok(out)
}

/// `progress <name>: on <observable> within <d> [when <expr>];`.
pub(super) fn read_progress(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Progress> {
    const SHAPE: &str = "`progress <name>: on <observable> within <duration> [when <expr>];`";
    let (name, colon, on, obs, within, d) = (
        ts.get(1).and_then(|t| word(t, rd.src)),
        ts.get(2).is_some_and(|t| is_punct(t, rd.src, ":")),
        ts.get(3).and_then(|t| word(t, rd.src)) == Some("on"),
        ts.get(4).and_then(|t| word(t, rd.src)),
        ts.get(5).and_then(|t| word(t, rd.src)) == Some("within"),
        ts.get(6),
    );
    let (Some(name), true, true, Some(obs), true, Some(d)) = (name, colon, on, obs, within, d)
    else {
        return Err(bad(
            rd,
            span_of(&ts[1..], span),
            format!("expected {SHAPE}"),
        ));
    };
    let v = value(std::slice::from_ref(d), rd.src)?;
    let within_s = rd.qty(&v, Kind::Time)?;
    let when = match ts.get(7) {
        None => None,
        Some(w) if word(w, rd.src) == Some("when") && ts.len() > 8 => Some(text(rd, &ts[8..])),
        Some(t) => {
            return Err(bad(
                rd,
                t.span(),
                format!("expected `when <expr>` or `;`; {SHAPE}"),
            ));
        }
    };
    Ok(Progress {
        name: Symbol::new(name),
        observable: Symbol::new(obs),
        within_s,
        when,
        span: rd.span(span),
    })
}

/// `variant <name> within(<set> | derived);`.
pub(super) fn read_variant(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Variant> {
    const SHAPE: &str = "`variant <name> within(<unmodelled set> | derived);`";
    let [_, n, w, Tt::Group(Delim::Paren, inner, _)] = ts else {
        return Err(bad(
            rd,
            span_of(&ts[1..], span),
            format!("expected {SHAPE}"),
        ));
    };
    let (Some(name), Some("within"), [e]) = (word(n, rd.src), word(w, rd.src), inner.as_slice())
    else {
        return Err(bad(
            rd,
            span_of(&ts[1..], span),
            format!("expected {SHAPE}"),
        ));
    };
    let Some(eps) = word(e, rd.src) else {
        return Err(bad(
            rd,
            e.span(),
            format!("expected a set name or `derived`; {SHAPE}"),
        ));
    };
    Ok(Variant {
        name: Symbol::new(name),
        eps: (eps != "derived").then(|| Symbol::new(eps)),
        span: rd.span(span),
    })
}

/// `R26324 eps_unaccounted` for a `variant` whose `within(eps)` names no `unmodelled` set.
pub(super) fn check_variants(rd: &mut Rd<'_>, sets: &[UnmodelledSet], variants: &[Variant]) {
    for v in variants {
        let Some(eps) = &v.eps else { continue };
        if !sets.iter().any(|s| &s.name == eps) {
            rd.diag_at(
                "R26324",
                v.span.clone(),
                format!(
                    "`within({eps})` names no `unmodelled` set; declare `unmodelled {eps} {{ .. }}` \
                     or write `within(derived)`"
                ),
            );
        }
    }
}
