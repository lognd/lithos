//! The value of a `const` item, evaluated when the item is read (quartzite 7; IC-QZ bump
//! ~GMDEY6P). The forms are those of `const pole_pairs: int<1..=32> = 7`,
//! `const v_bus_nom: V<..> = 24V` and the constructor call of `const cfg: PidCfg<..> =
//! PidCfg(kp: 0.8[V/A], .., d_filter: .identity, aw: back_calc(0.5Hz), limits: -12V..=12V)`: numbers,
//! quantities, `.variants`, calls of constructors, intervals, lists and `bool`. Any other form is
//! not evaluated: the item stays deferred.

use regolith_diag::Symbol;
use regolith_num::Exact;

use super::{Kind, R, Rd, V, Val, scale_of, unit_of};
use crate::types::ConstVal;

/// The value of `v`, or `None` for a form this reader does not evaluate.
pub(super) fn eval(rd: &mut Rd<'_>, v: &Val) -> R<Option<ConstVal>> {
    Ok(match &v.v {
        V::Int(n) => i64::try_from(*n).ok().map(ConstVal::Int),
        V::Word(w) if w == "true" || w == "false" => Some(ConstVal::Bool(w == "true")),
        V::Dot(name) => Some(ConstVal::Variant(Symbol::new(name))),
        V::Qty(text) => quantity(rd, v, text)?,
        V::Neg(inner) => match eval(rd, inner)? {
            Some(ConstVal::Int(n)) => n.checked_neg().map(ConstVal::Int),
            Some(ConstVal::Quantity { value, unit }) => Exact::from_int(0)
                .checked_sub(&value)
                .ok()
                .map(|value| ConstVal::Quantity { value, unit }),
            _ => None,
        },
        V::Binary(op, _, lo, hi) if op == "..=" || op == ".." => {
            match (eval(rd, lo)?, eval(rd, hi)?) {
                (Some(lo), Some(hi)) => Some(ConstVal::Range {
                    lo: Box::new(lo),
                    hi: Box::new(hi),
                    inclusive: op == "..=",
                }),
                _ => None,
            }
        }
        V::List(items) => items
            .iter()
            .map(|i| eval(rd, i))
            .collect::<R<Option<Vec<_>>>>()?
            .map(ConstVal::List),
        V::Call(path, args) => {
            let mut out = Vec::new();
            for a in args {
                let Some(val) = eval(rd, &a.val)? else {
                    return Ok(None);
                };
                out.push((a.name.as_deref().map(Symbol::new), val));
            }
            Some(ConstVal::Call {
                name: Symbol::new(path.join(".")),
                args: out,
            })
        }
        _ => None,
    })
}

/// A quantity literal: a known unit in its base unit, a bracketed unit expression as written.
fn quantity(rd: &mut Rd<'_>, v: &Val, text: &str) -> R<Option<ConstVal>> {
    let unit = unit_of(text);
    if let Some(expr) = unit.strip_prefix('[').and_then(|u| u.strip_suffix(']')) {
        let num = &text[..text.len() - unit.len()];
        return Ok(Exact::from_decimal(num)
            .ok()
            .map(|value| ConstVal::Quantity {
                value,
                unit: Symbol::new(expr),
            }));
    }
    let Some((kind, ..)) = scale_of(unit) else {
        return Ok(None);
    };
    let base = match kind {
        Kind::Time => "s",
        Kind::Freq => "Hz",
        Kind::Volt => "V",
        Kind::Amp => "A",
        Kind::Ratio if unit == "%" => "1",
        Kind::Ratio => "dB",
    };
    let value = rd.qty(v, kind)?;
    Ok(Some(ConstVal::Quantity {
        value,
        unit: Symbol::new(base),
    }))
}
