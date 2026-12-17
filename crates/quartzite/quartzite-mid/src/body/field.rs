//! The field of a held `Latest` reference or of a call result as the argument of a call (ticket
//! ~55ZFQ0T, decision N14-L460): `rf.id` and `i.d` of `std.control.pid(rf.id - i.d, ..)`.
//!
//! A held reference is the one word its `get` loaded (N14-L454); a field is cut from that word at
//! its layout offset and sign-extended, so the two fields of one reference are always one snapshot.
//! A call result is the block the call filled (N14-L452); a field is the word at its stored index.
//! A field of another scale than the parameter is converted exactly: a coarser parameter takes
//! `round_even(m / 2^k)`, a finer one takes `m 2^k` (refused when that leaves one word), and the
//! result is saturated where the interval of the field leaves the range of the parameter. A field
//! of another unit, a missing field or a plain number where a quantity is wanted is refused by name.

use quartzite_front::{DeclTy, FnItem, FnSummary, Num, Ty};
use quartzite_lir::{IcmpPred, LirTy, Op, ShiftBitOp, SpanPos, Symbol, Value};

use super::call::ParamBind;
use super::{Env, FnBuilder};

/// A field of a `layout` held in a word, or of the result block of a built `fn` (IC-QZ bump
/// N14-L460, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldBind {
    /// The field's name in the source (`id`, `d`).
    pub name: Symbol,
    /// The byte offset of the field in the word or the result block.
    pub offset: u32,
    /// The bytes the field occupies: 1, 2 or 4.
    pub bytes: u8,
    /// The unit head of a quantity (`A`), `None` for a plain number.
    pub unit: Option<Symbol>,
    /// The binary scale exponent: the mantissa is the value times `2^frac` (and `10^dec`).
    pub frac: u8,
    /// The decimal scale exponent: the mantissa is the value times `10^dec` (and `2^frac`);
    /// `pct<u16>` is 4 (IC-QZ bump ~M1VJFXW, additive; N14-L492). Zero for every binary scale.
    pub dec: u8,
    /// The least mantissa.
    pub lo: i128,
    /// The greatest mantissa.
    pub hi: i128,
}

/// The integer `2^frac * 10^dec`: the denominator of a scale `m * 2^-frac * 10^-dec`, or `None`
/// when it leaves 62 bits.
pub(super) fn scale_den(frac: u8, dec: u8) -> Option<i64> {
    let bin = 1_i64.checked_shl(u32::from(frac)).filter(|x| *x > 0)?;
    bin.checked_mul(10_i64.checked_pow(u32::from(dec))?)
}

impl FieldBind {
    /// A whole word at offset 0 holding a mantissa in `lo..=hi` at the scale `frac`.
    pub(super) fn word(name: &Symbol, unit: Symbol, frac: u8, lo: i128, hi: i128) -> FieldBind {
        FieldBind {
            name: name.clone(),
            offset: 0,
            bytes: 4,
            unit: Some(unit),
            frac,
            dec: 0,
            lo,
            hi,
        }
    }
}

/// The unit a type names: a quantity's, or the first quantity among a layout's type arguments.
fn unit_of(t: &DeclTy) -> Option<Symbol> {
    match t {
        DeclTy::Quantity { unit, .. } => Some(unit.clone()),
        DeclTy::Named { args, .. } => args.iter().find_map(unit_of),
        _ => None,
    }
}

/// `2^frac * 10^dec` for a scale `1 / den`, or `None` when `den` is no such number (a scale that
/// is not a binary-decimal product is left out of the fields and its read is refused by name).
fn split_den(den: u128) -> Option<(u8, u8)> {
    let twos = den.trailing_zeros();
    let rest = den >> twos;
    let (mut fives, mut r) = (0_u32, rest);
    while r % 5 == 0 {
        r /= 5;
        fives += 1;
    }
    // `den = 2^twos 5^fives` is `2^(twos - fives) 10^fives` only when no twos are missing
    (r == 1 && twos >= fives)
        .then(|| (u8::try_from(twos - fives).ok(), u8::try_from(fives).ok()))
        .and_then(|(f, d)| Some((f?, d?)))
}

/// The fields a typed `fn` stores, one word each, in result order; a field whose scale is no
/// `2^-f 10^-d` (binary times decimal, `pct<u16>` is `10^-4`) is left out (its read is refused by
/// name).
pub(super) fn result_fields(item: &FnItem, s: &FnSummary) -> Vec<FieldBind> {
    let unit = item.ret.as_ref().and_then(unit_of);
    s.fields
        .iter()
        .enumerate()
        .filter_map(|(k, f)| {
            let den = u128::try_from(f.scale.den).ok().filter(|d| *d > 0)?;
            let (frac, dec) = (f.scale.num == 1).then(|| split_den(den)).flatten()?;
            Some(FieldBind {
                name: Symbol::new(f.name.as_str()),
                offset: u32::try_from(4 * k).unwrap_or(u32::MAX),
                bytes: 4,
                unit: unit.clone(),
                frac,
                dec,
                lo: f.lo,
                hi: f.hi,
            })
        })
        .collect()
}

/// A number type as a field at `offset` of `bytes`.
pub(crate) fn number_field(
    name: &Symbol,
    ty: &DeclTy,
    offset: u32,
    bytes: u8,
) -> Option<FieldBind> {
    let n: &Num = match ty {
        DeclTy::Scalar(Ty::Num(n))
        | DeclTy::Quantity {
            repr: Ty::Num(n), ..
        } => n,
        _ => return None,
    };
    Some(FieldBind {
        name: name.clone(),
        offset,
        bytes,
        unit: unit_of(ty),
        frac: n.frac,
        dec: n.dec,
        lo: i128::from(n.lo),
        hi: i128::from(n.hi),
    })
}

fn unit_text(u: Option<&Symbol>) -> String {
    u.map_or("a plain number".to_owned(), |u| format!("of unit `{u}`"))
}

impl FnBuilder<'_> {
    /// The `i32` of `<holder>.<name>` at the scale of `p`.
    pub(super) fn field_argument(
        &mut self,
        holder: &Symbol,
        name: &Symbol,
        p: &ParamBind,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<Value, String> {
        let (word, fb) = self.field_word(holder, name, env, at)?;
        self.rescale(word, &fb, p, at)
            .map_err(|why| format!("the field `{name}` of `{holder}`: {why}"))
    }

    /// The mantissa of `<holder>.<name>` as an `i32` word (cut and sign-extended) and the field.
    pub(super) fn field_word(
        &mut self,
        holder: &Symbol,
        name: &Symbol,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<(Value, FieldBind), String> {
        let no_field = || format!("`{holder}` has no field `{name}` this lowering reads");
        let find = |fs: &[FieldBind]| fs.iter().find(|f| &f.name == name).cloned();
        let (word, fb) = if let Some((_, w, param)) =
            self.latest.iter().find(|(n, _, _)| n == holder).cloned()
        {
            let l = env.latest_binds.iter().find(|l| l.param == param);
            let fb = l.and_then(|l| find(&l.fields)).ok_or_else(no_field)?;
            if u64::from(fb.offset) + u64::from(fb.bytes) > l.map_or(0, |l| l.bytes) {
                return Err(format!("the field `{name}` lies outside the held word"));
            }
            (self.cut(w, &fb, at), fb)
        } else if let Some((_, sym, ix)) =
            self.results.iter().find(|(n, _, _)| n == holder).cloned()
        {
            let fb = env
                .fns
                .get(ix)
                .and_then(|f| find(&f.fields))
                .ok_or_else(no_field)?;
            let addr = self.def(
                self.addr_ty,
                Op::Addr {
                    sym,
                    offset: u64::from(fb.offset),
                },
                at,
            );
            (self.def(LirTy::I32, self.load(addr), at), fb)
        } else {
            return Err(format!("`{holder}` is no held reference or call result"));
        };
        Ok((word, fb))
    }

    /// The field `fb` of the word `w`, sign-extended when the type is signed.
    fn cut(&mut self, w: Value, fb: &FieldBind, at: &SpanPos) -> Value {
        let bits = 8 * i64::from(fb.bytes);
        let start = 8 * i64::from(fb.offset);
        if fb.bytes >= 4 {
            return w;
        }
        if fb.lo < 0 {
            let left = 32 - bits - start;
            let v = if left > 0 {
                self.bits(ShiftBitOp::Shl, w, left, at)
            } else {
                w
            };
            return self.bits(ShiftBitOp::Ashr, v, 32 - bits, at);
        }
        let v = if start > 0 {
            self.bits(ShiftBitOp::Lshr, w, start, at)
        } else {
            w
        };
        let mask = self.word((1_i64 << bits) - 1, at);
        self.bitv(ShiftBitOp::And, v, mask, at)
    }

    /// The mantissa `m` of `fb` at the scale of `p`: exact, or saturated at the range of `p`.
    pub(super) fn rescale(
        &mut self,
        word: Value,
        fb: &FieldBind,
        p: &ParamBind,
        at: &SpanPos,
    ) -> Result<Value, String> {
        if fb.unit != p.unit {
            return Err(format!(
                "it is {} where the parameter is {}",
                unit_text(fb.unit.as_ref()),
                unit_text(p.unit.as_ref())
            ));
        }
        if fb.dec != p.dec {
            return Err(format!(
                "its decimal scale is 10^-{} where the parameter's is 10^-{}: convert it with `.to`",
                fb.dec, p.dec
            ));
        }
        let (mut lo, mut hi) = (fb.lo, fb.hi);
        let mut m = word;
        if p.frac > fb.frac {
            let up = u32::from(p.frac - fb.frac);
            let scale = |x: i128| x.checked_shl(up).filter(|y| y >> up == x);
            let (least, most) = (scale(lo), scale(hi));
            let (Some(least), Some(most)) = (least, most) else {
                return Err(
                    "its mantissa at the parameter's scale needs more than one word".into(),
                );
            };
            if least < i128::from(i32::MIN) || most > i128::from(i32::MAX) {
                return Err(
                    "its mantissa at the parameter's scale needs more than one word".into(),
                );
            }
            (lo, hi) = (least, most);
            m = self.bits(ShiftBitOp::Shl, m, i64::from(up), at);
        } else if p.frac < fb.frac {
            let k = u32::from(fb.frac - p.frac);
            if k > 30 {
                return Err("its scale is more than 30 bits finer than the parameter's".into());
            }
            let d = 1_i128 << k;
            lo = super::call::round_even_i128(lo, d);
            hi = super::call::round_even_i128(hi, d);
            let by = self.word(1_i64 << k, at);
            m = self.round_even_div(m, by, at);
        }
        if lo < p.lo {
            let k = self.word(i64::try_from(p.lo).map_err(|_| "a range past 64 bits")?, at);
            let below = self.icmp(IcmpPred::Slt, m, k, at);
            m = self.select(below, k, m, at);
        }
        if hi > p.hi {
            let k = self.word(i64::try_from(p.hi).map_err(|_| "a range past 64 bits")?, at);
            let above = self.icmp(IcmpPred::Slt, k, m, at);
            m = self.select(above, k, m, at);
        }
        Ok(m)
    }
}
