//! The values a task body builds from its handles and from calls (lithos 12.1, 12.5, B14.4;
//! quartzite 15.5): `s.read()`, `l.get()`, `<v> orelse return`, `<v> catch return`, `<v>.wind(<k>)`,
//! a call of a program `fn` and the names and lists that carry them to one.
//!
//! These are not numbers of the interval typer: a reading has the error bound of its sense chain,
//! which the board decides, so the front types only the form here. A name that a later file
//! declares (a `const`, a `fn`) is checked at the end of the program, from [`Pending`].

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::body::Cx;
use super::{Arg, Kind, R, Rd, Unsup, V, Val, scale_of, unit_of};
use crate::ops::{self, Recv};
use crate::types::{
    ConstItem, DeclTy, FnItem, FnParam, Num, ParamTy, Rich, RichTy, SharedItem, Stmt, Ty,
};

/// Whether `m` is a method of a `Sensor<..>` in the table of `std` (the words come from `ops`).
fn reads_sensor(m: &str) -> bool {
    ops::find(Recv::Sensor, m).is_some()
}

/// Whether `m` is a method of a `Latest<..>` in the table of `std`.
fn reads_latest(m: &str) -> bool {
    ops::find(Recv::Latest, m).is_some()
}

/// The forms, for a message.
const RICH: &str = "a `<sensor>.read()`, a `<latest>.get()`, `<v> orelse return`, `<v> catch return`, `<v>.wind(<const>)`, \
                    a call of a program `fn`, a bound name or a list of them";

/// A name a later file may declare, to be checked when every file is read.
pub(crate) struct Pending {
    /// Where it is written.
    pub(crate) at: regolith_diag::Span,
    /// What is to hold.
    pub(crate) check: Check,
}

/// What is checked of a name at the end of the program.
pub(crate) enum Check {
    /// A `const` of an integer type, the `k` of `.wind(k)`.
    Count(Symbol),
    /// A `const` or `shared` object.
    Name(Symbol),
    /// A program `fn` called with this many arguments.
    Call(Symbol, usize),
    /// The error argument of a `std.control.pid` call against the `Q` of its configuration.
    PidError(Symbol, Rich),
}

/// Whether `v` is a value of this module rather than an expression of the interval typer.
pub(super) fn is_rich(cx: &Cx<'_>, v: &Val) -> bool {
    match &v.v {
        V::OrReturn(..) | V::Ref(_) | V::List(_) => true,
        V::Method(_, name, _) => name == "wind",
        V::Binary(_, _, l, r) => is_rich(cx, l) || is_rich(cx, r),
        V::Path(segs) => match segs.as_slice() {
            [p, f] => cx.bind(p).is_some() || (f == "sat" && cx.param(p).is_some()),
            _ => false,
        },
        V::Word(w) => cx.bind(w).is_some(),
        V::Call(segs, _) => match segs.as_slice() {
            [p, m] if cx.param(p).is_some() => {
                (reads_sensor(m) && cx.shared_param(p).is_none()) || reads_latest(m)
            }
            [f] => !super::body::is_kernel(f) && !cx.names_a_number(f),
            [s, ..] => s == "std",
            _ => false,
        },
        _ => false,
    }
}

/// The comparison operators of a condition.
const COMPARE: [&str; 6] = ["==", "!=", "<=", ">=", "<", ">"];

/// The condition of an `if` over values of the handles: one comparison, as `v.hi > 31.2V`.
pub(super) fn condition(cx: &Cx<'_>, rd: &mut Rd<'_>, v: &Val) -> R<Rich> {
    match &v.v {
        V::Binary(op, ..) if COMPARE.contains(&op.as_str()) => Ok(value(cx, rd, v)?.0),
        _ => Err(rd
            .unsupported_val_as(v, "a comparison of values, `v.hi > 31.2V`")
            .into()),
    }
}

/// A reading: `<sensor>.read() catch return`, or a name bound to one.
fn is_reading(cx: &Cx<'_>, r: &Rich) -> bool {
    match r {
        Rich::OrReturn(inner) => matches!(**inner, Rich::Read { .. }),
        Rich::Bound(n) => cx.readings.contains(n),
        _ => false,
    }
}

/// `<l> <cmp> <r>`: a `bool`. A reading carries an error bound, so it is compared by its ends
/// (`.hi`, `.lo`) and never as a whole (`R25406 end_not_chosen`, 10.1).
fn compare(cx: &Cx<'_>, rd: &mut Rd<'_>, op: &str, lhs: &Val, rhs: &Val) -> R<(Rich, RichTy)> {
    let (left, lt) = value(cx, rd, lhs)?;
    plain(rd, lt, lhs.span)?;
    let (right, rt) = value(cx, rd, rhs)?;
    plain(rd, rt, rhs.span)?;
    for (side, operand) in [(lhs, &left), (rhs, &right)] {
        if is_reading(cx, operand) {
            return Err(rd.user_note(
                "R25406",
                side.span,
                format!(
                    "`{}` carries an error bound, so `{op}` is three-valued, not a `bool`; \
                     write `.hi` or `.lo` to choose a side",
                    side.span.text(rd.src)
                ),
            ));
        }
    }
    Ok((
        Rich::Cmp {
            op: Symbol::new(op),
            l: Box::new(left),
            r: Box::new(right),
        },
        RichTy::Value,
    ))
}

/// A quantity literal: a ratio (`%`), or a magnitude in its base unit.
fn quantity(rd: &mut Rd<'_>, text: &str, v: &Val) -> R<(Rich, RichTy)> {
    let unit = unit_of(text);
    let kind = scale_of(unit).map_or(Kind::Volt, |(k, ..)| k);
    let base = match kind {
        Kind::Time => "s",
        Kind::Freq => "Hz",
        Kind::Volt => "V",
        Kind::Amp => "A",
        Kind::Ratio if unit == "%" => {
            return super::pwm::ratio(rd, v).map(|r| (Rich::Ratio(r), RichTy::Value));
        }
        Kind::Ratio => {
            return Err(rd
                .unsupported_val_as(v, "a quantity in s, Hz, V, A or a percentage")
                .into());
        }
    };
    let value = rd.qty(v, kind)?;
    Ok((
        Rich::Quantity {
            value,
            unit: Symbol::new(base),
        },
        RichTy::Value,
    ))
}

/// `let <name> = <value>;` of such a value.
pub(super) fn bind(cx: &mut Cx<'_>, rd: &mut Rd<'_>, name: &str, v: &Val, span: Span) -> R<Stmt> {
    let (value, ty) = value(cx, rd, v)?;
    if is_reading(cx, &value) {
        cx.readings.push(Symbol::new(name));
    }
    cx.binds.push((Symbol::new(name), ty));
    Ok(Stmt::Bind {
        name: Symbol::new(name),
        ty,
        value,
        span: rd.span(span),
    })
}

/// The count of arguments of a std call is the parameters', the trailing reference `r` of `pid`
/// optional (R25301).
fn arity(rd: &mut Rd<'_>, path: &str, params: &[FnParam], args: &[Arg], v: &Val) -> R<()> {
    let optional = usize::from(params.last().is_some_and(|p| p.name.as_str() == "r"));
    if args.len() > params.len() || args.len() + optional < params.len() {
        return Err(rd.user_note(
            "R25301",
            v.span,
            format!(
                "`{path}` takes {} arguments, the call passes {}",
                params.len() - optional,
                args.len()
            ),
        ));
    }
    Ok(())
}

/// A call of a std function: the name is in the table and the count of arguments is its, with
/// the trailing reference `r` of `pid` optional.
fn std_call(cx: &Cx<'_>, rd: &mut Rd<'_>, path: &str, args: &[Arg], v: &Val) -> R<(Rich, RichTy)> {
    let Some(f) = super::decl::std_fn(path) else {
        return Err(rd
            .unsupported_val_as(
                v,
                "a call of a std function this toolchain declares (`std.control.pid`)",
            )
            .into());
    };
    arity(rd, path, &f.params, args, v)?;
    let args_out = plain_values(cx, rd, args)?;
    if let ([e, Rich::Bound(cfg), ..], [e_val, ..]) = (args_out.as_slice(), args)
        && f.name.as_str() == "pid"
    {
        rd.pending.push(Pending {
            at: rd.span(e_val.val.span),
            check: Check::PidError(cfg.clone(), e.clone()),
        });
    }
    Ok((
        Rich::Call {
            callee: Symbol::new(path),
            args: args_out,
        },
        RichTy::Value,
    ))
}

/// The interval of mantissas of the error argument of `pid`, each operand held in `q`: a reading,
/// a name or a field is converted to the scale of `Q` and saturated at its range (the lowering
/// does it), a count is itself; `None` for a form this check does not follow.
fn error_interval(e: &Rich, q: (i128, i128)) -> Option<(i128, i128)> {
    match e {
        Rich::Int(n) => Some((i128::from(*n), i128::from(*n))),
        Rich::OrReturn(inner) => error_interval(inner, q),
        Rich::Read { .. } | Rich::Bound(_) | Rich::Field { .. } | Rich::Quantity { .. } => Some(q),
        Rich::Bin { op, l, r } => {
            let (x, y) = (error_interval(l, q)?, error_interval(r, q)?);
            match op.as_str() {
                "+" => Some((x.0 + y.0, x.1 + y.1)),
                "-" => Some((x.0 - y.1, x.1 - y.0)),
                "*" => {
                    let ends = [x.0 * y.0, x.0 * y.1, x.1 * y.0, x.1 * y.1];
                    Some((*ends.iter().min()?, *ends.iter().max()?))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The bits of the signed word that holds `lo..=hi`.
fn word_bits(lo: i128, hi: i128) -> u32 {
    (1..=127)
        .find(|n| lo >= -(1_i128 << (n - 1)) && hi < (1_i128 << (n - 1)))
        .unwrap_or(128)
}

/// The unit and number type `Q` of the `PidCfg<Q, U>` const `cfg`; `None` for any other
/// configuration, which is the lowering's to refuse.
fn cfg_q(consts: &[ConstItem], cfg: &Symbol) -> Option<(Symbol, Num)> {
    let item = consts.iter().find(|c| &c.name == cfg)?;
    let Some(DeclTy::Named { name, args }) = &item.ty else {
        return None;
    };
    match (name.as_str(), args.as_slice()) {
        (
            "PidCfg",
            [
                DeclTy::Quantity {
                    unit,
                    repr: Ty::Num(q),
                },
                _,
            ],
        ) => Some((unit.clone(), *q)),
        _ => None,
    }
}

/// The signed word one bit wider than `Q`: twice its range, widened to hold every difference.
fn error_word(q: Num) -> (i128, i128) {
    let (lo, hi) = (i128::from(q.lo), i128::from(q.hi));
    ((2 * lo).min(lo - hi), (2 * hi + 1).max(hi - lo))
}

/// `R25001 narrowing_without_mode` when the error argument of a `pid` call does not fit the error
/// word: `Q`'s word one bit wider, which holds any difference of two `Q` values (lithos 4.12,
/// N14-L446, N14-L464).
fn pid_error(
    rd: &mut Rd<'_>,
    at: regolith_diag::Span,
    cfg: &Symbol,
    e: &Rich,
    consts: &[ConstItem],
) {
    let Some((unit, q)) = cfg_q(consts, cfg) else {
        return;
    };
    let (wlo, whi) = error_word(q);
    let Some((lo, hi)) = error_interval(e, (i128::from(q.lo), i128::from(q.hi))) else {
        return;
    };
    if lo >= wlo && hi <= whi {
        return;
    }
    rd.diag_at(
        "R25001",
        at,
        format!(
            "the error argument of `std.control.pid` lies in {lo}..={hi} (mantissas of `{unit}` at 2^-{}), which does not fit the error word of {} bits ({wlo}..={whi}), one bit wider than `Q`; the call does not narrow it, so pass a difference of two `Q` values or narrow it first with `.to(<type>, .sat)`",
            q.frac,
            word_bits(wlo, whi),
        ),
    );
}

/// The arguments of a call, each a plain value.
fn plain_values(cx: &Cx<'_>, rd: &mut Rd<'_>, args: &[Arg]) -> R<Vec<Rich>> {
    let mut out = Vec::new();
    for a in args {
        let (r, ty) = value(cx, rd, &a.val)?;
        plain(rd, ty, a.val.span)?;
        out.push(r);
    }
    Ok(out)
}

/// `?T` and a fallible reading are not plain values (Q25802).
fn plain(rd: &mut Rd<'_>, ty: RichTy, at: Span) -> R<()> {
    match ty {
        RichTy::Value => Ok(()),
        RichTy::Read | RichTy::Get => Err(rd.user_note(
            "Q25802",
            at,
            format!(
                "`{}` is {} to handle it",
                at.text(rd.src),
                if ty == RichTy::Get {
                    "a `?T` here; add `orelse return`"
                } else {
                    "a `T ! Err` here; add `catch return`"
                }
            ),
        )),
    }
}

/// `<operand> orelse return` or `<operand> catch return`: the word must fit the operand (Q20324).
fn or_return(
    cx: &Cx<'_>,
    rd: &mut Rd<'_>,
    inner: &Val,
    handler: &str,
    at: regolith_syntax::Span,
) -> R<(Rich, RichTy)> {
    let (r, ty) = value(cx, rd, inner)?;
    let operand = inner.span.text(rd.src);
    let wrong = match (ty, handler) {
        (RichTy::Read, "orelse") => Some(format!(
            "`{operand}` can fail, and the word for a failure is `catch`; `orelse` is for \
             a value that is absent"
        )),
        (RichTy::Get, "catch") => Some(format!(
            "`{operand}` can be absent, and the word for that is `orelse`; `catch` is for \
             a failure"
        )),
        _ => None,
    };
    if let Some(note) = wrong {
        // The finding stands; the value goes on as with the right word.
        let at = rd.span(at);
        rd.diag_at("Q20324", at, note);
    }
    if ty == RichTy::Value {
        return Err(Unsup::new(
            handler,
            inner.span,
            format!(
                "`{handler} return` after `{}`, which cannot fail; this toolchain reads it \
                 after a `read()` or a `get()`",
                inner.span.text(rd.src)
            ),
        )
        .into());
    }
    Ok((Rich::OrReturn(Box::new(r)), RichTy::Value))
}

/// `<l> <op> <r>` over plain values.
fn arithmetic(cx: &Cx<'_>, rd: &mut Rd<'_>, op: &str, lhs: &Val, rhs: &Val) -> R<(Rich, RichTy)> {
    let (left, lt) = value(cx, rd, lhs)?;
    plain(rd, lt, lhs.span)?;
    let (right, rt) = value(cx, rd, rhs)?;
    plain(rd, rt, rhs.span)?;
    Ok((
        Rich::Bin {
            op: Symbol::new(op),
            l: Box::new(left),
            r: Box::new(right),
        },
        RichTy::Value,
    ))
}

/// `<param>.sat` of a `Saturating` parameter, or `<bound>.<field>`.
fn path(cx: &Cx<'_>, rd: &mut Rd<'_>, segs: &[String], v: &Val) -> R<(Rich, RichTy)> {
    match segs {
        [name, field] if field == "sat" => match cx.param(name) {
            Some((index, decl)) if matches!(decl.ty, ParamTy::Saturating(_)) => {
                Ok((Rich::Sat { param: index }, RichTy::Value))
            }
            _ => Err(rd
                .unsupported_val_as(v, "`.sat` of a `Saturating` parameter")
                .into()),
        },
        [name, field]
            if cx.readings.iter().any(|r| r.as_str() == name)
                && !matches!(field.as_str(), "hi" | "lo" | "nominal") =>
        {
            Err(rd.user_note(
                "R25301",
                v.span,
                format!("`{name}` is a reading: its fields are `.hi`, `.lo` and `.nominal`, not `.{field}`"),
            ))
        }
        [name, field] if cx.bind(name).is_some() => Ok((
            Rich::Field {
                of: Box::new(Rich::Bound(Symbol::new(name))),
                name: Symbol::new(field),
            },
            RichTy::Value,
        )),
        _ => Err(rd.unsupported_val_as(v, RICH).into()),
    }
}

/// `&<state>` of an aggregate `static`.
fn reference(cx: &Cx<'_>, rd: &mut Rd<'_>, inner: &Val, v: &Val) -> R<(Rich, RichTy)> {
    match &inner.v {
        V::Word(w) if cx.aggregates.iter().any(|a| a.name.as_str() == w) => {
            Ok((Rich::Ref(Symbol::new(w)), RichTy::Value))
        }
        V::Word(w) => Err(rd.unresolved(w, inner.span)),
        _ => Err(rd
            .unsupported_val_as(v, "`&<state>` of an aggregate `static`")
            .into()),
    }
}

/// `[a, b, ..]` of plain values.
fn list(cx: &Cx<'_>, rd: &mut Rd<'_>, items: &[Val]) -> R<(Rich, RichTy)> {
    let mut out = Vec::new();
    for item in items {
        let (rich, ty) = value(cx, rd, item)?;
        plain(rd, ty, item.span)?;
        out.push(rich);
    }
    Ok((Rich::List(out), RichTy::Value))
}

/// A plain value (not `?T`, not a fallible reading) of the handles.
pub(super) fn plain_value(cx: &Cx<'_>, rd: &mut Rd<'_>, v: &Val) -> R<Rich> {
    let (r, ty) = value(cx, rd, v)?;
    plain(rd, ty, v.span)?;
    Ok(r)
}

fn value(cx: &Cx<'_>, rd: &mut Rd<'_>, v: &Val) -> R<(Rich, RichTy)> {
    match &v.v {
        V::Word(w) => {
            let ty = cx.bind(w).unwrap_or_else(|| {
                rd.pending.push(Pending {
                    at: rd.span(v.span),
                    check: Check::Name(Symbol::new(w)),
                });
                RichTy::Value
            });
            Ok((Rich::Bound(Symbol::new(w)), ty))
        }
        V::Call(segs, args) => match segs.as_slice() {
            [p, m] if cx.param(p).is_some() && (reads_sensor(m) || reads_latest(m)) => {
                handle(cx, rd, p, m, args.is_empty(), v)
            }
            [s, ..] if s == "std" => std_call(cx, rd, &segs.join("."), args, v),
            [f] => {
                let mut out = Vec::new();
                for a in args {
                    if a.name.is_some() {
                        return Err(rd.unsupported_val_as(&a.val, RICH).into());
                    }
                    let (r, ty) = value(cx, rd, &a.val)?;
                    plain(rd, ty, a.val.span)?;
                    out.push(r);
                }
                rd.pending.push(Pending {
                    at: rd.span(v.span),
                    check: Check::Call(Symbol::new(f), out.len()),
                });
                Ok((
                    Rich::Call {
                        callee: Symbol::new(f),
                        args: out,
                    },
                    RichTy::Value,
                ))
            }
            _ => Err(rd.unsupported_val_as(v, RICH).into()),
        },
        V::OrReturn(inner, handler, at) => or_return(cx, rd, inner, handler, *at),
        V::Method(base, name, Some(args)) if name == "wind" => {
            let (r, ty) = value(cx, rd, base)?;
            if ty == RichTy::Get {
                plain(rd, ty, base.span)?;
            }
            let [k] = args.as_slice() else {
                return Err(rd.unsupported_val_as(v, "`.wind(<const>)`").into());
            };
            let V::Word(by) = &k.val.v else {
                return Err(rd
                    .unsupported_val_as(&k.val, "the name of a `const`, `.wind(pole_pairs)`")
                    .into());
            };
            rd.pending.push(Pending {
                at: rd.span(k.val.span),
                check: Check::Count(Symbol::new(by)),
            });
            Ok((
                Rich::Wind {
                    of: Box::new(r),
                    by: Symbol::new(by),
                },
                RichTy::Value,
            ))
        }
        V::Binary(op, _, lhs, rhs) if matches!(op.as_str(), "+" | "-" | "*" | "/") => {
            arithmetic(cx, rd, op, lhs, rhs)
        }
        V::Binary(op, _, lhs, rhs) if COMPARE.contains(&op.as_str()) => {
            compare(cx, rd, op, lhs, rhs)
        }
        V::Qty(text) => quantity(rd, text, v),
        V::Path(segs) => path(cx, rd, segs, v),
        V::Ref(inner) => reference(cx, rd, inner, v),
        V::Int(n) => match i64::try_from(*n) {
            Ok(n) => Ok((Rich::Int(n), RichTy::Value)),
            Err(_) => Err(rd.unsupported_val_as(v, RICH).into()),
        },
        V::List(items) => list(cx, rd, items),
        _ => Err(rd.unsupported_val_as(v, RICH).into()),
    }
}

/// `<param>.read()` or `<param>.get()`.
fn handle(
    cx: &Cx<'_>,
    rd: &mut Rd<'_>,
    param: &str,
    method: &str,
    no_args: bool,
    v: &Val,
) -> R<(Rich, RichTy)> {
    let Some((i, p)) = cx.param(param) else {
        return Err(rd.unresolved(param, v.span));
    };
    let (want, rich, ty) = if reads_sensor(method) {
        (
            matches!(p.ty, ParamTy::Sensor(_)),
            Rich::Read { param: i },
            RichTy::Read,
        )
    } else {
        (
            matches!(p.ty, ParamTy::Latest(_)),
            Rich::Get { param: i },
            RichTy::Get,
        )
    };
    if !want || !no_args {
        let on = if reads_sensor(method) {
            "a `Sensor<..>`"
        } else {
            "a `Latest<..>`"
        };
        return Err(Unsup::new(
            method,
            v.span,
            format!(
                "`{}`; `.{method}()` is read on {on} parameter, with no arguments \
                 (`{param}` is `{}`)",
                v.span.text(rd.src),
                p.ty.spelling()
            ),
        )
        .into());
    }
    Ok((rich, ty))
}

/// The names the bodies wrote that a later file declares, against the program's items: `R20201`
/// for a name no item declares, `R25301` for a `.wind(k)` whose `k` is no integer and a call with
/// the wrong count of arguments.
pub(super) fn resolve(
    rd: &mut Rd<'_>,
    consts: &[ConstItem],
    shared: &[SharedItem],
    fns: &[FnItem],
) {
    for Pending { at, check } in std::mem::take(&mut rd.pending) {
        let (code, note) = match check {
            Check::Count(k) => match consts.iter().find(|c| c.name == k) {
                None => ("R20201", format!("`{k}` is not a `const` of the program")),
                Some(c) if is_integer(c.ty.as_ref()) => continue,
                Some(_) => (
                    "R25301",
                    format!("`{k}` is not an integer; `.wind(k)` covers the circle `k` times"),
                ),
            },
            Check::Name(n) => {
                if consts.iter().any(|c| c.name == n) || shared.iter().any(|s| s.name == n) {
                    continue;
                }
                ("R20201", format!("`{n}` is not in scope"))
            }
            Check::PidError(cfg, e) => {
                pid_error(rd, at, &cfg, &e, consts);
                continue;
            }
            Check::Call(f, got) => match fns.iter().find(|d| d.name == f) {
                None => ("R20201", format!("`{f}` is not a `fn` of the program")),
                Some(d) if d.params.len() == got => continue,
                Some(d) => (
                    "R25301",
                    format!(
                        "`{f}` takes {} arguments, the call passes {got}",
                        d.params.len()
                    ),
                ),
            },
        };
        rd.diag_at(code, at, note);
    }
}

/// An integer type, or one not written (`const k = 7;`).
fn is_integer(ty: Option<&DeclTy>) -> bool {
    match ty {
        None | Some(DeclTy::Range { .. }) => true,
        Some(DeclTy::Scalar(Ty::Num(n))) => n.frac == 0,
        Some(_) => false,
    }
}
