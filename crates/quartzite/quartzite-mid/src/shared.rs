//! `shared` objects: their layout, initial image and report line (quartzite 21.1 Atomic width, 29.5.5
//! runtime data; ticket ~8BBB3TS).
//!
//! An object no wider than the architecture's `atomic_width` is one aligned item and is read and
//! written by one access, so no masked region is needed; a wider one needs the masked region
//! decision N14-Q248 leaves out, and is refused at its line. The initial value is exact: a
//! quantity must be a whole number of its representation's unit, never rounded.

use quartzite_front::{ConstVal, DeclTy, Items, LayoutItem, Num, Refusal, SharedItem, Ty};
use quartzite_lir::{DataKind, Init, LirData, Place, Symbol};
use regolith_num::Exact;

/// One laid-out object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Object {
    /// The name in the source.
    pub(crate) name: Symbol,
    /// The initial image, padded to `size`.
    pub(crate) bytes: Vec<u8>,
    /// The alignment: the next power of two of the size.
    pub(crate) align: u64,
}

impl Object {
    /// `true` when the image is all zero bytes (`bss`).
    fn zero(&self) -> bool {
        self.bytes.iter().all(|b| *b == 0)
    }

    /// The report line: the size, the placement, the access count, the writers and their ceiling.
    pub(crate) fn report(&self, writers: &[Symbol], ceiling: Option<u32>) -> String {
        let w = if writers.is_empty() {
            "none".to_owned()
        } else {
            writers
                .iter()
                .map(Symbol::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let c = ceiling.map_or_else(String::new, |k| format!(", ceiling: level {k}"));
        format!(
            "shared {}: {} bytes, {}, one access, writers: {w}{c}",
            self.name,
            self.bytes.len(),
            if self.zero() { ".bss" } else { ".data" }
        )
    }

    /// The item of the unit `rt.shared`, in `space`.
    pub(crate) fn data(&self, space: &Symbol) -> LirData {
        let n = u64::try_from(self.bytes.len()).unwrap_or(u64::MAX);
        LirData {
            sym: Symbol::new(format!("@rt.shared.{}", self.name)),
            space: space.clone(),
            kind: if self.zero() {
                DataKind::Bss
            } else {
                DataKind::Data
            },
            place: Place::Default,
            vectors: false,
            align: self.align,
            init: vec![if self.zero() {
                Init::Zero(n)
            } else {
                Init::Bytes(self.bytes.clone())
            }],
        }
    }
}

/// Every `shared` object of the program in source order, or the refusal of the first that cannot be
/// built: an unevaluated value, a type this layout does not size, an initial value that needs
/// rounding, or a width over `atomic_width_bits` (N14-Q248).
pub(crate) fn objects(items: &Items, atomic_width_bits: u8) -> Result<Vec<Object>, Refusal> {
    items
        .shared
        .iter()
        .map(|s| object(s, &items.layouts, atomic_width_bits))
        .collect()
}

fn object(s: &SharedItem, layouts: &[LayoutItem], atomic_bits: u8) -> Result<Object, Refusal> {
    build(s, layouts, atomic_bits).map_err(|what| Refusal {
        form: "shared".to_owned(),
        span: s.span.clone(),
        what,
    })
}

/// The object of `s`, or the words of why it cannot be built.
fn build(s: &SharedItem, layouts: &[LayoutItem], atomic_bits: u8) -> Result<Object, String> {
    let value = s.value.as_ref().ok_or_else(|| {
        "the item `shared` is read and not built: its initial value is not evaluated".to_owned()
    })?;
    let (size, align) = layout(&s.ty, layouts)?;
    let raw = size;
    let align = size.next_power_of_two().max(align);
    let size = size.div_ceil(align) * align;
    if size * 8 > u64::from(atomic_bits) {
        return Err(format!(
            "`{}` is {} bits and the architecture's atomic_width is {atomic_bits} bits: its access \
             would need a masked region (quartzite 21.1), which this toolchain does not emit \
             (decision N14-Q248)",
            s.name,
            raw * 8
        ));
    }
    let mut bytes = Vec::new();
    emit(&s.ty, value, layouts, &mut bytes)?;
    bytes.resize(usize::try_from(size).unwrap_or(usize::MAX), 0);
    Ok(Object {
        name: s.name.clone(),
        bytes,
        align,
    })
}

/// The bytes a number type occupies: the least of 1, 2, 4, 8 that holds its mantissa interval.
fn num_bytes(n: &Num) -> u64 {
    let fits = |bits: u32| {
        if n.lo < 0 {
            let half = 1i128 << (bits - 1);
            i128::from(n.lo) >= -half && i128::from(n.hi) < half
        } else {
            i128::from(n.hi) < (1i128 << bits)
        }
    };
    [8, 16, 32]
        .into_iter()
        .find(|b| fits(*b))
        .map_or(8, |b| u64::from(b / 8))
}

/// The size and alignment of a type in bytes.
fn layout(ty: &DeclTy, layouts: &[LayoutItem]) -> Result<(u64, u64), String> {
    match ty {
        DeclTy::Scalar(Ty::Bool) => Ok((1, 1)),
        DeclTy::Scalar(Ty::Num(n))
        | DeclTy::Quantity {
            repr: Ty::Num(n), ..
        }
        | DeclTy::Rot {
            repr: Ty::Num(n), ..
        } => {
            let b = num_bytes(n);
            Ok((b, b))
        }
        DeclTy::Array { len, elem } => {
            let (s, a) = layout(elem, layouts)?;
            Ok((s * u64::from(*len), a))
        }
        DeclTy::Named { name, args } if args.is_empty() => {
            let l = layouts
                .iter()
                .find(|l| &l.name == name)
                .ok_or_else(|| format!("the type `{name}` is not a `layout` of the program"))?;
            let (mut off, mut align) = (0u64, 1u64);
            for f in &l.fields {
                let (s, a) = layout(&f.ty, layouts)?;
                off = off.div_ceil(a) * a + s;
                align = align.max(a);
            }
            Ok((off.div_ceil(align) * align, align))
        }
        other => Err(format!(
            "the type {other:?} has no layout in this toolchain"
        )),
    }
}

/// Append the little-endian image of `value` of type `ty`, padding fields to their alignment.
fn emit(
    ty: &DeclTy,
    value: &ConstVal,
    layouts: &[LayoutItem],
    out: &mut Vec<u8>,
) -> Result<(), String> {
    let pad_to = |out: &mut Vec<u8>, a: u64| {
        let a = usize::try_from(a).unwrap_or(1);
        out.resize(out.len().div_ceil(a) * a, 0);
    };
    match (ty, value) {
        (DeclTy::Scalar(Ty::Bool), ConstVal::Bool(b)) => out.push(u8::from(*b)),
        (DeclTy::Array { len, elem }, ConstVal::List(items)) if items.len() == *len as usize => {
            for v in items {
                emit(elem, v, layouts, out)?;
            }
        }
        (DeclTy::Named { name, .. }, ConstVal::Call { name: callee, args }) if name == callee => {
            let l = layouts
                .iter()
                .find(|l| &l.name == name)
                .ok_or_else(|| format!("the type `{name}` is not a `layout` of the program"))?;
            if args.len() != l.fields.len() {
                return Err(format!("`{name}` takes {} fields", l.fields.len()));
            }
            for (i, f) in l.fields.iter().enumerate() {
                let v = args
                    .iter()
                    .find(|(n, _)| n.as_ref() == Some(&f.name))
                    .or_else(|| args.get(i).filter(|(n, _)| n.is_none()))
                    .map(|(_, v)| v)
                    .ok_or_else(|| format!("no value for the field `{}`", f.name))?;
                let (_, a) = layout(&f.ty, layouts)?;
                pad_to(out, a);
                emit(&f.ty, v, layouts, out)?;
            }
        }
        (
            DeclTy::Scalar(Ty::Num(n))
            | DeclTy::Quantity {
                repr: Ty::Num(n), ..
            }
            | DeclTy::Rot {
                repr: Ty::Num(n), ..
            },
            v,
        ) => {
            let mant = mantissa(n, v)?;
            if mant < i128::from(n.lo) || mant > i128::from(n.hi) {
                return Err(format!(
                    "the mantissa {mant} is outside {}..={} of its type",
                    n.lo, n.hi
                ));
            }
            let b = usize::try_from(num_bytes(n)).unwrap_or(8);
            out.extend_from_slice(&mant.to_le_bytes()[..b]);
        }
        (t, v) => return Err(format!("the value {v:?} is not of the type {t:?}")),
    }
    Ok(())
}

/// The mantissa of a number value at the scale of its type, which must be a whole number.
fn mantissa(n: &Num, v: &ConstVal) -> Result<i128, String> {
    let dec = Exact::from_int(10i64.pow(u32::from(n.dec)));
    if n.dec != 0 && !matches!(v, ConstVal::Quantity { unit, .. } if unit.as_str() == "1") {
        return Err(format!(
            "the initial value {v:?} of a decimal scale (`pct`) must be a `%` literal or a \
             constant of one; a bare number is not a percentage (Q25512 pct_literal_unitless)"
        ));
    }
    let scaled = match v {
        ConstVal::Int(i) => Exact::from_int(*i)
            .checked_mul(&Exact::from_int(1i64 << n.frac))
            .ok(),
        ConstVal::Quantity { value, .. } => value
            .checked_mul(&Exact::from_int(1i64 << n.frac))
            .and_then(|x| x.checked_mul(&dec))
            .ok(),
        ConstVal::Fixed { mant, frac } if *frac == n.frac => Some(Exact::from_int(*mant)),
        _ => None,
    }
    .ok_or_else(|| format!("the value {v:?} is not a number of this type"))?;
    scaled.to_canonical().parse::<i128>().map_err(|_| {
        format!(
            "the initial value is not a whole number of 2^-{} 10^-{} of its unit: it would be \
                 rounded, and an initial value is never rounded",
            n.frac, n.dec
        )
    })
}

/// The number fields of a `layout` type with their byte offsets (N14-L460): the same placement as
/// [`layout`], each field at its alignment. A field that is no number is left out.
fn field_binds(ty: &DeclTy, layouts: &[LayoutItem]) -> Vec<crate::body::FieldBind> {
    let DeclTy::Named { name, args } = ty else {
        return Vec::new();
    };
    let Some(l) = layouts.iter().find(|l| &l.name == name && args.is_empty()) else {
        return Vec::new();
    };
    let mut off = 0u64;
    let mut out = Vec::new();
    for f in &l.fields {
        let Ok((size, align)) = layout(&f.ty, layouts) else {
            break;
        };
        off = off.div_ceil(align) * align;
        let bytes = u8::try_from(size).unwrap_or(u8::MAX);
        let at = u32::try_from(off).unwrap_or(u32::MAX);
        out.extend(crate::body::number_field(&f.name, &f.ty, at, bytes));
        off += size;
    }
    out
}

/// One [`LatestBind`] per `Latest<..>` parameter of `task` whose `run` argument names a `shared`
/// object, in parameter order (decision N14-L454). A parameter bound to anything else is left
/// out, and the lowering refuses its body by name.
pub(crate) fn latest_binds(
    items: &Items,
    objects: &[Object],
    task: &quartzite_front::Task,
    run: &quartzite_front::Run,
) -> Result<Vec<crate::body::LatestBind>, crate::types::MidFailure> {
    let mut out = Vec::new();
    for (i, _, h) in crate::sensors::handle_params(task, run, |t| {
        matches!(
            t,
            quartzite_front::ParamTy::Latest(_) | quartzite_front::ParamTy::Shared(_)
        )
    })? {
        let Some(o) = objects.iter().find(|o| &o.name == h) else {
            continue;
        };
        if !items.shared.iter().any(|s| &s.name == h) {
            continue;
        }
        let fields = items
            .shared
            .iter()
            .find(|s| &s.name == h)
            .map(|s| field_binds(&s.ty, &items.layouts))
            .unwrap_or_default();
        out.push(crate::body::LatestBind {
            param: u32::try_from(i).unwrap_or(u32::MAX),
            object: o.name.clone(),
            sym: Symbol::new(format!("@rt.shared.{}", o.name)),
            bytes: u64::try_from(o.bytes.len()).unwrap_or(u64::MAX),
            fields,
            preempted: false,
            raise: crate::body::Raise::Unneeded,
            cost: crate::body::Cost::none(),
        });
    }
    Ok(out)
}
