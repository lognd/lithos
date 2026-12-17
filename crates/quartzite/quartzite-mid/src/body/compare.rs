//! A comparison of two plain values of a task body (N14-L472): a field of a held `Latest`
//! reference or of a call result against an integer or a quantity (a literal or a named `const`),
//! or against another field of the same unit and scale. Both sides are mantissas in one `i32`
//! word, so the comparison is one signed `icmp` of exact integers; a side that is not known to be
//! such a word is refused by name.

use quartzite_front::{ConstItem, ConstVal, Rich};
use quartzite_lir::{IcmpPred, SpanPos, Symbol, Value};
use regolith_num::Exact;

use super::field::FieldBind;
use super::{Env, FnBuilder, MidFailure, unsupported};

/// One operand: a word read at run time, or a number known at compile time.
enum Side {
    Field(Value, FieldBind, String),
    Int(i64),
    Quantity(Exact, Symbol),
}

/// Whether `cond` is a comparison with no `.hi` or `.lo` face on either side.
pub(super) fn is_plain(cond: &Rich) -> bool {
    let Rich::Cmp { l, r, .. } = cond else {
        return false;
    };
    let face = |x: &Rich| match x {
        Rich::Field { of, name } => {
            matches!(&**of, Rich::Bound(_)) && matches!(name.as_str(), "hi" | "lo")
        }
        _ => false,
    };
    !face(l) && !face(r)
}

fn constant(consts: &[ConstItem], name: &Symbol) -> Option<Side> {
    consts
        .iter()
        .find_map(|c| match (&c.value, &c.name == name) {
            (Some(ConstVal::Int(n)), true) => Some(Side::Int(*n)),
            (Some(ConstVal::Quantity { value, unit }), true) => {
                Some(Side::Quantity(value.clone(), unit.clone()))
            }
            _ => None,
        })
}

impl FnBuilder<'_> {
    fn side(&mut self, x: &Rich, env: &Env<'_>, at: &SpanPos) -> Result<Side, String> {
        match x {
            Rich::Int(n) => Ok(Side::Int(*n)),
            Rich::Quantity { value, unit } => Ok(Side::Quantity(value.clone(), unit.clone())),
            Rich::Bound(n) => constant(env.consts, n).ok_or_else(|| {
                format!("`{n}` is not a `const` number or quantity of the program")
            }),
            Rich::Field { of, name } => {
                let Rich::Bound(holder) = &**of else {
                    return Err("a field of a value that is not a name".to_owned());
                };
                let (w, fb) = self.field_word(holder, name, env, at)?;
                if fb.hi > i128::from(i32::MAX) {
                    return Err(format!(
                        "`{holder}.{name}` is a 32-bit unsigned field; comparisons are in 32 signed bits"
                    ));
                }
                Ok(Side::Field(w, fb, format!("{holder}.{name}")))
            }
            _ => Err(
                "a comparison operand that is not a field of a held value, an integer, a quantity or a named `const`"
                    .to_owned(),
            ),
        }
    }

    /// The mantissa of a known number at the scale and unit of `f`.
    fn known_at(f: &FieldBind, what: &str, k: &Side) -> Result<i64, String> {
        let m = match (k, &f.unit) {
            (Side::Int(n), None) if f.frac == 0 && f.dec == 0 => i128::from(*n),
            (Side::Int(_), None) => {
                return Err(format!(
                    "`{what}` has {} fraction bits and a decimal scale of 10^-{}; compare it with a quantity or a field of its own scale, not a plain integer",
                    f.frac, f.dec
                ));
            }
            (Side::Quantity(v, u), Some(fu)) if u == fu => {
                let den = super::field::scale_den(f.frac, f.dec)
                    .ok_or_else(|| format!("the scale of `{what}` leaves 62 bits"))?;
                let scaled = v
                    .checked_mul(&Exact::from_int(den))
                    .map_err(|e| e.to_string())?;
                scaled
                    .to_shortest_decimal()
                    .ok()
                    .and_then(|s| s.parse::<i128>().ok())
                    .ok_or_else(|| {
                        format!(
                            "the constant is not an exact multiple of the scale of `{what}` (2^-{} 10^-{})",
                            f.frac, f.dec
                        )
                    })?
            }
            (Side::Quantity(_, u), Some(fu)) => {
                return Err(format!("`{what}` is in `{fu}`, the constant in `{u}`"));
            }
            (Side::Int(_), Some(fu)) => {
                return Err(format!(
                    "`{what}` is a quantity in `{fu}`; a plain integer is not one"
                ));
            }
            (Side::Quantity(_, u), None) => {
                return Err(format!(
                    "`{what}` is a plain number; the constant is a quantity in `{u}`"
                ));
            }
            (Side::Field(..), _) => return Err("internal: a field as a constant".to_owned()),
        };
        i64::try_from(m)
            .ok()
            .filter(|n| i32::try_from(*n).is_ok())
            .ok_or_else(|| format!("the constant compared with `{what}` is outside 32 bits"))
    }

    /// `<l> <op> <r>` over plain values: one signed compare.
    pub(super) fn plain_condition(
        &mut self,
        cond: &Rich,
        env: &Env<'_>,
        task: &str,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        let refuse = |why: String| unsupported(format!("task `{task}`: {why}"));
        let Rich::Cmp { op, l, r } = cond else {
            return Err(refuse(
                "a branch condition that is not a comparison".to_owned(),
            ));
        };
        let ls = self.side(l, env, at).map_err(&refuse)?;
        let rs = self.side(r, env, at).map_err(&refuse)?;
        let (a, b) = match (ls, rs) {
            (Side::Field(a, fa, na), Side::Field(b, fb, nb)) => {
                if fa.unit != fb.unit || fa.frac != fb.frac || fa.dec != fb.dec {
                    return Err(refuse(format!(
                        "`{na}` and `{nb}` differ in unit or scale; compare fields of one type"
                    )));
                }
                (a, b)
            }
            (Side::Field(held, bind, name), known) => {
                let counts = Self::known_at(&bind, &name, &known).map_err(&refuse)?;
                (held, self.word(counts, at))
            }
            (known, Side::Field(held, bind, name)) => {
                let counts = Self::known_at(&bind, &name, &known).map_err(&refuse)?;
                (self.word(counts, at), held)
            }
            _ => {
                return Err(refuse(
                    "a comparison of two constants; it reads no run-time value".to_owned(),
                ));
            }
        };
        let (pred, a, b) = match op.as_str() {
            "<" => (IcmpPred::Slt, a, b),
            "<=" => (IcmpPred::Sle, a, b),
            ">" => (IcmpPred::Slt, b, a),
            ">=" => (IcmpPred::Sle, b, a),
            "==" => (IcmpPred::Eq, a, b),
            "!=" => (IcmpPred::Ne, a, b),
            other => return Err(refuse(format!("the comparison `{other}`"))),
        };
        Ok(self.icmp(pred, a, b, at))
    }
}
