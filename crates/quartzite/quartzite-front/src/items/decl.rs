//! Declared types and the items that carry them (quartzite 7, 8, lithos 4.3, 4.12, 14.5.4):
//! quantity types `V<fixed<i16, frac: 11>>`, `rot2<u16>`, `int<lo..=hi>`, arrays `[N]T` and named types,
//! and the typed `const`, `shared`, `layout` and `fn` items. A `fn` is read to its signature; its
//! body holds the W6 math and is not read.

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::body::ty_of_text;
use super::{R, Rd, Tt, Unsup, V, Val, scale_of, unit_of, unsupported_at, word};
use crate::outcome::{self, Finding, TypeError, TypeKind, TypeSyntax};
use crate::types::{DeclTy, FnItem, FnParam, LayoutField, LayoutItem, Ty};

/// The std types and their arity (lithos 4.12, 14.5.4).
const STD_TYPES: [(&str, usize); 7] = [
    ("void", 0),
    ("SatFace", 0),
    ("PidState", 1),
    ("PidCfg", 2),
    ("Dq", 1),
    ("AlphaBeta", 1),
    ("Duty3", 0),
];

/// The signatures of the std names a program calls (lithos 4.12, 14.5.4), as the spec writes
/// them. `Q` and `U` are the type parameters of the std function. Types and signatures only: the
/// bodies are not read.
const STD_FNS: [&str; 5] = [
    "pid(e: Q +/- auto, cfg: PidCfg<Q, U>, st: &PidState<U>, sat: SatFace, r: Q) -> U",
    "pwm_sat() -> SatFace",
    "clarke_park(ia: A<fixed<i16, frac: 11>> +/- auto, ib: A<fixed<i16, frac: 11>> +/- auto, theta: rot2<u16>) -> Dq<A<fixed<i16, frac: 11>>> +/- auto",
    "inv_park(v: [2]V<fixed<i16, frac: 11>>, theta: rot2<u16>) -> AlphaBeta<V<fixed<i16, frac: 11>>>",
    "svm(v: AlphaBeta<V<fixed<i16, frac: 11>>>) -> Duty3",
];

/// The std function of dotted path `path` (`std.control.pid`, `pwm.sat`), its signature read from
/// the spec's text; `None` for a name this table does not hold.
pub fn std_fn(path: &str) -> Option<FnItem> {
    let (key, sig) = match path {
        "std.control.pid" | "pid" => ("pid", STD_FNS[0]),
        "pwm.sat" => ("pwm.sat", STD_FNS[1]),
        "std.control.clarke_park" | "clarke_park" => ("clarke_park", STD_FNS[2]),
        "std.control.inv_park" | "inv_park" => ("inv_park", STD_FNS[3]),
        "std.control.svm" | "svm" => ("svm", STD_FNS[4]),
        _ => return None,
    };
    let f = parse_sig(sig, 0, &mut None)?;
    Some(FnItem {
        name: Symbol::new(key),
        params: f.params,
        ret: f.ret,
        ret_syntax: None,
        ret_tol_auto: f.ret_tol_auto,
        span: regolith_diag::Span {
            file: "std".to_owned(),
            line: 0,
            col: 0,
            end_line: 0,
            end_col: 0,
        },
        body: None,
        typed: None,
    })
}

/// The std modules a `use` may name and the items each holds (lithos 3.6; quartzite 4.12): what
/// `use std.<module>.{item}` resolves against. `None` for a module this toolchain does not hold.
pub fn std_module_items(module: &str) -> Option<&'static [&'static str]> {
    match module {
        "control" => Some(&["pid", "clarke_park", "inv_park", "svm"]),
        "pwm" => Some(&["sat"]),
        _ => None,
    }
}

/// Whether `name` is a std type with `n` arguments.
fn std_type(name: &str, n: usize) -> bool {
    STD_TYPES.iter().any(|(s, a)| *s == name && *a == n)
}

fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && cs.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Split `text` at the commas outside any bracket.
fn split_top(text: &str) -> Option<Vec<&str>> {
    let (mut depth, mut from) = (0_i32, 0);
    let mut out = Vec::new();
    for (i, c) in text.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&text[from..i]);
                from = i + 1;
            }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    (depth == 0).then(|| {
        if !text[from..].trim().is_empty() {
            out.push(&text[from..]);
        }
        out
    })
}

/// A declared type from its text.
pub(crate) fn parse_ty(text: &str) -> Option<DeclTy> {
    let t: String = super::body::squeezed(text);
    // a `&T` parameter is typed as its `T`: a reference is a mode of the call, not of the type
    let t = t.strip_prefix('&').unwrap_or(&t).to_owned();
    if let Some(ty) = ty_of_text(&t) {
        return Some(DeclTy::Scalar(ty));
    }
    if let Some(rest) = t.strip_prefix('[') {
        let (n, elem) = rest.split_once(']')?;
        return Some(DeclTy::Array {
            len: n.parse().ok()?,
            elem: Box::new(parse_ty(elem)?),
        });
    }
    let (name, inner) = match t.split_once('<') {
        Some((n, r)) => (n, Some(r.strip_suffix('>')?)),
        None => (t.as_str(), None),
    };
    if !is_ident(name) {
        return None;
    }
    match (name, inner) {
        ("rot2", Some(i)) => match ty_of_text(i)? {
            n @ Ty::Num(_) => Some(DeclTy::Rot { repr: n }),
            Ty::Bool => None,
        },
        ("int", Some(i)) => {
            let (lo, hi) = i.split_once("..=")?;
            Some(DeclTy::Range {
                lo: lo.parse().ok()?,
                hi: hi.parse().ok()?,
            })
        }
        (unit, Some(i)) if scale_of(unit).is_some() => match ty_of_text(i)? {
            repr @ Ty::Num(_) => Some(DeclTy::Quantity {
                unit: Symbol::new(unit),
                repr,
            }),
            Ty::Bool => None,
        },
        (_, None) if scale_of(name).is_some() => None,
        (_, inner) => {
            let mut args = Vec::new();
            for a in split_top(inner.unwrap_or_default())? {
                args.push(parse_ty(a)?);
            }
            Some(DeclTy::Named {
                name: Symbol::new(name),
                args,
            })
        }
    }
}

/// Whether `text` is a bare unit in a type position (`Hz`, `ns`): a kind-ambiguous type.
fn bare_unit(text: &str) -> bool {
    let t = text.trim();
    is_ident(t) && scale_of(t).is_some()
}

/// The first name of `t` that is neither a std type nor in `layouts`.
pub(crate) fn unresolved<'t>(t: &'t DeclTy, layouts: &[Symbol]) -> Option<&'t Symbol> {
    match t {
        DeclTy::Named { name, args } => {
            if !(std_type(name.as_str(), args.len())
                || args.is_empty() && layouts.iter().any(|l| l == name))
            {
                return Some(name);
            }
            args.iter().find_map(|a| unresolved(a, layouts))
        }
        DeclTy::Array { elem, .. } => unresolved(elem, layouts),
        _ => None,
    }
}

/// The declared type written in `ts`: `R20102` for a bare unit, a refusal for a form this
/// toolchain does not read.
pub(super) fn read_ty(rd: &mut Rd<'_>, ts: &[Tt<'_>]) -> R<DeclTy> {
    let (Some(first), Some(last)) = (ts.first(), ts.last()) else {
        return Err(Unsup::item("type", "a type is missing").into());
    };
    let at = Span::new(first.span().start, last.span().end);
    let text = at.text(rd.src);
    if bare_unit(text) {
        return Err(rd.user_note(
            "R20102",
            at,
            format!("`{text}` is a unit, not a type: write `{text}<repr>` with a representation, for example `{text}<fixed<i16, frac: 11>>`"),
        ));
    }
    if let Some(stop) = super::body::misfit_stop(rd, first.span(), text) {
        return Err(stop);
    }
    parse_ty(text).ok_or_else(|| {
        Unsup::new(
            word(first, rd.src).unwrap_or(text),
            first.span(),
            format!("the type `{text}`; this toolchain reads a scalar, `<unit><<repr>>`, `rot2<u16>`, `int<lo..=hi>`, `[N]T` or a named type"),
        )
        .into()
    })
}

/// The decimal of a literal's number text as `mant / 10^dec`; `None` for an exponent form.
fn decimal(num: &str) -> Option<(i128, u32)> {
    let clean: String = num.chars().filter(|c| *c != '_').collect();
    let (whole, frac) = clean.split_once('.').unwrap_or((&clean, ""));
    let mant = format!("{whole}{frac}").parse().ok()?;
    Some((mant, u32::try_from(frac.len()).ok()?))
}

/// The value `v` of a `const` or `shared` against its declared type `ty`: a quantity literal of
/// the unit's kind, exact at the representation's scale and inside its interval, a number where a
/// quantity is expected (`R25201`), an integer inside an `int<..>` range. Other values are not
/// checked here.
pub(super) fn check_value(rd: &mut Rd<'_>, ty: &DeclTy, v: &Val, layouts: &[LayoutItem]) -> R<()> {
    match (ty, &v.v) {
        // `[a, b, ..]` of `[N]T`: each element against `T`
        (DeclTy::Array { elem, .. }, V::List(items)) => items
            .iter()
            .try_for_each(|i| check_value(rd, elem, i, layouts)),
        // `L(<field>: <value>, ..)` of a `layout L`: the fields are the layout's, each checked
        (DeclTy::Named { name, args }, V::Call(callee, call_args))
            if args.is_empty() && callee.len() == 1 && callee[0] == name.as_str() =>
        {
            let Some(l) = layouts.iter().find(|l| l.name == *name) else {
                return Ok(()); // a std constructor
            };
            let mut stop = None;
            for a in call_args {
                let field = a
                    .name
                    .as_deref()
                    .and_then(|n| l.fields.iter().find(|f| f.name.as_str() == n));
                let r = match (field, &a.name_span) {
                    (Some(f), _) => check_value(rd, &f.ty, &a.val, layouts),
                    (None, at) => Err(rd.unresolved(
                        a.name.as_deref().unwrap_or("field"),
                        at.unwrap_or(a.val.span),
                    )),
                };
                if let Err(e) = r {
                    stop = Some(e);
                }
            }
            stop.map_or(Ok(()), Err)
        }
        (DeclTy::Quantity { unit, .. }, V::Int(_)) => Err(rd.user_note(
            "R25201",
            v.span,
            format!(
                "`{}` has no unit where a `{unit}` quantity is expected; write the unit after the number, for example `{}{unit}`",
                v.span.text(rd.src),
                v.span.text(rd.src)
            ),
        )),
        (DeclTy::Quantity { unit, repr }, V::Qty(t)) => {
            let lit_unit = unit_of(t);
            let (Some((lk, lden, lmul)), Some((uk, uden, umul))) =
                (scale_of(lit_unit), scale_of(unit.as_str()))
            else {
                return Ok(()); // a bracketed unit expression, an unknown unit: `units()` reported
            };
            if lk != uk {
                return Err(rd.user_note(
                    "R25301",
                    v.span,
                    format!("`{t}` is not a `{unit}` quantity: the dimensions differ"),
                ));
            }
            let Ty::Num(n) = repr else { return Ok(()) };
            let Some((mant, dec)) = decimal(&t[..t.len() - lit_unit.len()]) else {
                return Ok(());
            };
            let num = mant
                .checked_mul(i128::from(lmul))
                .and_then(|x| x.checked_mul(i128::from(uden)))
                .and_then(|x| x.checked_mul(1_i128 << n.frac));
            let den = 10_i128
                .checked_pow(dec)
                .and_then(|x| x.checked_mul(i128::from(lden)))
                .and_then(|x| x.checked_mul(i128::from(umul)));
            let (Some(num), Some(den)) = (num, den) else {
                return Ok(());
            };
            if num % den != 0 {
                return Err(rd.user_note(
                    "R25009",
                    v.span,
                    format!("`{t}` is not exact at scale 2^-{}; write `.to(<type>, .round)`", n.frac),
                ));
            }
            let m = num / den;
            if m < i128::from(n.lo) || m > i128::from(n.hi) {
                return Err(rd.user_note(
                    "R25001",
                    v.span,
                    format!("`{t}` is outside {}..={} at scale 2^-{}", n.lo, n.hi, n.frac),
                ));
            }
            Ok(())
        }
        // an integer literal of an integer or `fixed<iN, frac: f>` type: the mantissa `n * 2^f` must lie
        // in the type's interval; nothing is wrapped or truncated
        (DeclTy::Scalar(Ty::Num(num)), V::Int(_) | V::Neg(_)) if num.dec == 0 => {
            check_int_fits(rd, num, v)
        }
        (DeclTy::Range { lo, hi }, V::Int(n)) => check_in_range(rd, (*lo, *hi), *n, v.span),
        _ => Ok(()),
    }
}

/// `R25001` when `n` is outside `lo..=hi`.
fn check_in_range(rd: &mut Rd<'_>, (lo, hi): (i64, i64), n: u64, at: Span) -> R<()> {
    if i64::try_from(n).is_ok_and(|n| n >= lo && n <= hi) {
        return Ok(());
    }
    Err(rd.user_note("R25001", at, format!("{n} is outside {lo}..={hi}")))
}

/// `Q25102 const_not_fit_destination` when the integer literal `v` is outside `num`.
fn check_int_fits(rd: &mut Rd<'_>, num: &crate::types::Num, v: &Val) -> R<()> {
    let n = match &v.v {
        V::Int(n) => Some(i128::from(*n)),
        V::Neg(inner) => match &inner.v {
            V::Int(n) => Some(-i128::from(*n)),
            _ => return Ok(()),
        },
        _ => None,
    };
    let fits = n
        .and_then(|n| n.checked_mul(1_i128 << num.frac))
        .is_some_and(|m| m >= i128::from(num.lo) && m <= i128::from(num.hi));
    if fits {
        return Ok(());
    }
    Err(rd.user_note(
        "Q25102",
        v.span,
        format!(
            "`{}` does not fit its type: the mantissa interval is {}..={} at scale 2^-{}",
            v.span.text(rd.src),
            num.lo,
            num.hi,
            num.frac
        ),
    ))
}

/// `<field>: <type>` entries of a `layout` block.
pub(super) fn layout_field(rd: &mut Rd<'_>, f: &[Tt<'_>]) -> R<LayoutField> {
    let name = f.first().and_then(|t| word(t, rd.src));
    let (Some(name), true) = (name, f.len() > 2) else {
        return Err(unsupported_at(f, rd.src, "`<field>: <type>`").into());
    };
    Ok(LayoutField {
        name: Symbol::new(name),
        ty: read_ty(rd, &f[2..])?,
    })
}

/// A parsed signature.
struct Sig {
    params: Vec<FnParam>,
    ret: Option<DeclTy>,
    ret_syntax: Option<TypeSyntax>,
    ret_tol_auto: bool,
}

/// A signature `name(p: T [+/- auto], ..) [-> R [+/- auto]]` from its text.
fn parse_sig(text: &str, base: u32, refused: &mut Option<Finding>) -> Option<Sig> {
    let open = text.find('(')?;
    let mut depth = 0_i32;
    let mut close = None;
    for (i, c) in text.char_indices().skip(open) {
        match c {
            '(' | '<' | '[' => depth += 1,
            ')' | '>' | ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            close = Some(i);
            break;
        }
    }
    let close = close?;
    let mut params = Vec::new();
    for p in split_top(&text[open + 1..close])? {
        let (n, ty) = p.split_once(':')?;
        let (ty, tol_auto) = split_tol(ty);
        let (decl, syntax) = read_ty_text(text, ty, base, refused)?;
        params.push(FnParam {
            name: Symbol::new(n.trim()),
            ty: decl,
            syntax,
            tol_auto,
        });
    }
    let tail = text[close + 1..].trim();
    let (ret, ret_syntax, ret_tol_auto) = match tail.strip_prefix("->") {
        Some(r) => {
            let (r, tol) = split_tol(r);
            let (decl, syntax) = read_ty_text(text, r, base, refused)?;
            (Some(decl), syntax, tol)
        }
        None if tail.is_empty() => (None, None, false),
        None => return None,
    };
    Some(Sig {
        params,
        ret,
        ret_syntax,
        ret_tol_auto,
    })
}

/// The declared type of `ty`, a piece of `text` (which starts at offset `base` of the source), and
/// its syntax when it uses an outcome form or an inferred argument. A spelling the spec refuses is
/// left in `refused`.
fn read_ty_text(
    text: &str,
    ty: &str,
    base: u32,
    refused: &mut Option<Finding>,
) -> Option<(DeclTy, Option<TypeSyntax>)> {
    if let Some(fix) = super::body::fraction_misfit(ty) {
        let from =
            ty.as_ptr() as usize - text.as_ptr() as usize + (ty.len() - ty.trim_start().len());
        let at = base + u32::try_from(from).ok()?;
        *refused = Some(Finding {
            code: "R10201",
            slug: "syntax_unexpected",
            span: Span::new(at, at + 1),
            fixit: Some(fix),
        });
        return None;
    }
    if !ty.contains(['?', '!']) && !ty.contains("..") {
        return Some((parse_ty(ty)?, None));
    }
    let at = ty.as_ptr() as usize - text.as_ptr() as usize;
    let at = base + u32::try_from(at).ok()?;
    match outcome::parse_type(ty, at) {
        Ok(t) => {
            let plain = plain_of(&t)?;
            Some((parse_ty(plain)?, Some(t)))
        }
        Err(TypeError::Refused(f)) => {
            *refused = Some(f);
            None
        }
        Err(TypeError::Unread(_)) => None,
    }
}

/// The name at the bottom of an outcome type: the type the image would hold for its ok value.
fn plain_of(t: &TypeSyntax) -> Option<&str> {
    match &t.kind {
        TypeKind::Named(n) => Some(n),
        TypeKind::Paren(i) | TypeKind::Optional(i) => plain_of(i),
        TypeKind::Outcome { ok, .. } => plain_of(ok),
        TypeKind::Ctor { prefix, inner } if prefix.starts_with('&') => plain_of(inner),
        TypeKind::Ctor { .. } => None,
    }
}

/// A type text without its `+/- auto` suffix, and whether it had one.
fn split_tol(ty: &str) -> (&str, bool) {
    let t = ty.trim_end();
    match t
        .strip_suffix("auto")
        .map(str::trim_end)
        .and_then(|r| r.strip_suffix("+/-"))
    {
        Some(r) => (r, true),
        None => (t, false),
    }
}

/// `fn <name>(<params>) [-> <type>] { .. }`: the signature; the body is kept as its span.
pub(super) fn read_fn(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<FnItem> {
    const SHAPE: &str = "`fn <name>(<param>: <type>, ..) [-> <type>] { .. }`";
    let Some(name) = ts.get(1).and_then(|t| word(t, rd.src)) else {
        return Err(unsupported_at(ts.get(1..).unwrap_or_default(), rd.src, SHAPE).into());
    };
    let body = ts.iter().position(|t| matches!(t, Tt::Block(_)));
    let end = body.map_or(span.end, |b| ts[b].span().start);
    let sig = Span::new(ts[1].span().start, end).text(rd.src);
    let sig = sig.trim_end().trim_end_matches(';');
    if let Some((off, f)) = sig_spelling(sig) {
        let at = ts[1].span().start + u32::try_from(off).unwrap_or(0);
        return Err(super::spelling::raise(rd, Span::new(at, at + 1), f));
    }
    let mut refused = None;
    let Some(f) = parse_sig(sig, ts[1].span().start, &mut refused) else {
        if let Some(f) = refused {
            let why = format!("{}: write `{}`", f.slug, f.fixit.as_deref().unwrap_or(""));
            let stop = rd.user_note(f.code, f.span, why);
            if let (Some(fix), Some(d)) = (f.fixit, rd.diags.pop()) {
                rd.diags.push(d.fixit(regolith_diag::FixIt {
                    text: format!("write `{fix}`"),
                    replace: None,
                }));
            }
            return Err(stop);
        }
        return Err(unsupported_at(&ts[1..], rd.src, SHAPE).into());
    };
    Ok(FnItem {
        name: Symbol::new(name),
        params: f.params,
        ret: f.ret,
        ret_syntax: f.ret_syntax,
        ret_tol_auto: f.ret_tol_auto,
        span: rd.span(span),
        body: body.map(|b| rd.span(ts[b].span())),
        typed: None,
    })
}

/// A number type of lithos that this toolchain does not build yet (quartzite 3.1, 4.1, 9.1).
pub(crate) fn unbuilt_number(name: &str) -> bool {
    matches!(
        name,
        "u32" | "u64" | "i64" | "f32" | "f64" | "be16" | "be32" | "be64" | "le16" | "le32" | "le64"
    )
}

/// The lithos spelling of a number type written as in C (1.7: `uint8_t` is written `u8` here).
pub(crate) fn c_number_spelling(name: &str) -> Option<&'static str> {
    Some(match name {
        "uint8_t" => "u8",
        "uint16_t" => "u16",
        "uint32_t" => "u32",
        "uint64_t" => "u64",
        "int8_t" => "i8",
        "int16_t" => "i16",
        "int32_t" | "int" => "i32",
        "int64_t" => "i64",
        "float" => "f32",
        "double" => "f64",
        _ => return None,
    })
}

/// The first old fixed-point spelling or over-wide integer in the parameter and result types of the
/// signature `sig`: the byte offset of the start of that type, and the finding (decision N14-M240).
fn sig_spelling(sig: &str) -> Option<(usize, super::spelling::Found)> {
    let open = sig.find('(')?;
    let mut depth = 0_i32;
    let mut close = None;
    for (i, c) in sig.char_indices().skip(open) {
        match c {
            '(' | '<' | '[' => depth += 1,
            ')' | '>' | ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            close = Some(i);
            break;
        }
    }
    let close = close?;
    let offset = |piece: &str| {
        piece.as_ptr() as usize - sig.as_ptr() as usize + (piece.len() - piece.trim_start().len())
    };
    let mut types: Vec<&str> = Vec::new();
    for p in split_top(&sig[open + 1..close])? {
        types.push(split_tol(p.split_once(':')?.1).0);
    }
    if let Some(r) = sig[close + 1..].trim().strip_prefix("->") {
        types.push(split_tol(r).0);
    }
    types
        .into_iter()
        .find_map(|t| super::spelling::find(t.trim()).map(|f| (offset(t), f)))
}
