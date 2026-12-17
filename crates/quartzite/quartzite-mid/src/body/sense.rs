//! A `Sensor` handle of a task body (quartzite 12.1; decisions D12, N14-Q290, N14-C155, N14-Q292).
//!
//! A chain-bound reading is the counts of the converter with the chain's map held at compile time:
//! `value(c) = zero.nom + scale.nom * c`, with the bound `b(c) = hw(zero) + hw(scale) * c + offset +
//! noise_floor + lsb / 2`. So `.hi` is `value + b` and `.lo` is `value - b`, each affine in `c`, and a
//! comparison of `.hi` or `.lo` with a constant is a comparison of counts with a constant, found at
//! compile time by exact arithmetic (no float): the count where the line crosses the constant.

use quartzite_front::Rich;
use quartzite_lir::Symbol;
use regolith_num::Exact;

/// `a + b * counts`, exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Affine {
    /// The value at zero counts.
    pub a: Exact,
    /// The change per count.
    pub b: Exact,
}

/// What a `Sensor` parameter is bound to: where its counts are read and the map that turns them into a
/// value and its bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorBind {
    /// The parameter's index in the task.
    pub param: u32,
    /// The sense chain, for a message.
    pub chain: Symbol,
    /// The unit of the reading, `V`.
    pub unit: Symbol,
    /// The address space of the converter.
    pub space: Symbol,
    /// The address of the result register.
    pub addr: u64,
    /// The register's width in bits: 8, 16 or 32.
    pub reg_bits: u8,
    /// The bit of the register the counts start at (`DR.RDATA`, `JDR1.JDATA`: 0).
    pub shift: u8,
    /// The width of the counts field in bits.
    pub width: u8,
    /// The resolution of the converter in bits, `counts` run `0..2^counts`.
    pub counts: u8,
    /// `zero.nom + scale.nom * c`.
    pub value: Affine,
    /// `hw(zero) + hw(scale) * c + offset + noise_floor + lsb / 2`.
    pub bound: Affine,
}

/// Which face of a reading a comparison reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Face {
    Hi,
    Lo,
}

/// A condition on the counts `c` of a reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Counts {
    Always,
    Never,
    /// `c >= n`.
    AtLeast(u64),
    /// `c < n`.
    Below(u64),
}

/// A comparison operator, with the operands as `<bound face> <op> <constant>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Gt,
    Ge,
    Lt,
    Le,
}

impl Op {
    fn parse(s: &str) -> Option<Op> {
        const OPS: [(&str, Op); 4] = [(">", Op::Gt), (">=", Op::Ge), ("<", Op::Lt), ("<=", Op::Le)];
        OPS.iter().find(|(t, _)| *t == s).map(|(_, o)| *o)
    }

    /// The operator with its operands swapped: `k < x` is `x > k`.
    fn flip(self) -> Op {
        match self {
            Op::Gt => Op::Lt,
            Op::Ge => Op::Le,
            Op::Lt => Op::Gt,
            Op::Le => Op::Ge,
        }
    }
}

/// A comparison of a face of a bound reading with a constant, read from the `Rich` of a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FaceCmp<'r> {
    /// The name the reading is bound to.
    pub(crate) name: &'r Symbol,
    pub(crate) face: Face,
    pub(crate) op: String,
    pub(crate) unit: &'r Symbol,
    pub(crate) k: &'r Exact,
}

/// `<v>.hi <op> <quantity>` or `<quantity> <op> <v>.lo`, the operator turned to read the face first.
pub(crate) fn face_cmp<'r>(
    cond: &'r Rich,
    consts: &'r [quartzite_front::ConstItem],
) -> Result<FaceCmp<'r>, String> {
    let Rich::Cmp { op, l, r } = cond else {
        return Err("a branch condition that is not a comparison".to_owned());
    };
    let (op, (name, face), (k, unit)) = match (
        face_of(l),
        quantity_of(r, consts),
        quantity_of(l, consts),
        face_of(r),
    ) {
        (Some(f), Some(q), _, _) => (op.to_string(), f, q),
        (_, _, Some(q), Some(f)) => (flipped(op.as_str()), f, q),
        _ => {
            return Err(other_operand(l, r, consts));
        }
    };
    Ok(FaceCmp {
        name,
        face,
        op,
        unit,
        k,
    })
}

fn face_of(x: &Rich) -> Option<(&Symbol, Face)> {
    let Rich::Field { of, name } = x else {
        return None;
    };
    match (&**of, name.as_str()) {
        (Rich::Bound(n), "hi") => Some((n, Face::Hi)),
        (Rich::Bound(n), "lo") => Some((n, Face::Lo)),
        _ => None,
    }
}

fn quantity_of<'r>(
    x: &'r Rich,
    consts: &'r [quartzite_front::ConstItem],
) -> Option<(&'r Exact, &'r Symbol)> {
    match x {
        Rich::Quantity { value, unit } => Some((value, unit)),
        Rich::Bound(n) => consts.iter().find_map(|c| match (&c.value, &c.name == n) {
            (Some(quartzite_front::ConstVal::Quantity { value, unit }), true) => {
                Some((value, unit))
            }
            _ => None,
        }),
        _ => None,
    }
}

/// Why the operands of a comparison of a face are not a face and a quantity known at compile time.
fn other_operand(l: &Rich, r: &Rich, consts: &[quartzite_front::ConstItem]) -> String {
    let other = if face_of(l).is_some() { r } else { l };
    let named = |n: &Symbol| consts.iter().find(|c| &c.name == n);
    match other {
        Rich::Bound(n) => match named(n) {
            Some(_) => format!("the `const` `{n}` is not a quantity, so a face cannot be compared with it"),
            None => format!(
                "`{n}` is not a `const` of the program: a face is compared with a quantity known at compile time (a literal or a named `const`), not with a value read at run time"
            ),
        },
        Rich::Field { .. } => "a face compared with a field, a value read at run time; the threshold in counts must be known at compile time (a literal quantity or a named `const`)".to_owned(),
        _ => "a comparison that is not `<v>.hi` or `<v>.lo` against a quantity".to_owned(),
    }
}

fn flipped(op: &str) -> String {
    Op::parse(op).map_or_else(
        || op.to_owned(),
        |o| {
            match o.flip() {
                Op::Gt => ">",
                Op::Ge => ">=",
                Op::Lt => "<",
                Op::Le => "<=",
            }
            .to_owned()
        },
    )
}

fn at(line: &Affine, c: u64) -> Result<Exact, String> {
    let n = i64::try_from(c).map_err(|_| "counts out of range".to_owned())?;
    let m = line
        .b
        .checked_mul(&Exact::from_int(n))
        .map_err(|e| e.to_string())?;
    line.a.checked_add(&m).map_err(|e| e.to_string())
}

/// The line of a face: `value + bound` for `.hi`, `value - bound` for `.lo`.
fn face_line(bind: &SensorBind, face: Face) -> Result<Affine, String> {
    let both = |x: &Exact, y: &Exact| match face {
        Face::Hi => x.checked_add(y),
        Face::Lo => x.checked_sub(y),
    };
    Ok(Affine {
        a: both(&bind.value.a, &bind.bound.a).map_err(|e| e.to_string())?,
        b: both(&bind.value.b, &bind.bound.b).map_err(|e| e.to_string())?,
    })
}

/// The condition on counts that `<face> <op> k` is, over `0..2^counts`.
///
/// # Errors
/// A sentence naming the comparison: an operator other than `> >= < <=`, a face that does not rise
/// with the counts, a resolution above 32 bits.
pub(crate) fn threshold(bind: &SensorBind, cmp: &FaceCmp<'_>) -> Result<Counts, String> {
    let op = Op::parse(&cmp.op).ok_or_else(|| {
        format!(
            "`{}` on `{}`: only `>`, `>=`, `<` and `<=` compare a bound",
            cmp.op, bind.chain
        )
    })?;
    if cmp.unit != &bind.unit {
        return Err(format!(
            "a comparison in `{}` of a reading of chain `{}` in `{}`",
            cmp.unit, bind.chain, bind.unit
        ));
    }
    if bind.counts == 0 || bind.counts > 32 {
        return Err(format!("a {}-bit converter", bind.counts));
    }
    let l = face_line(bind, cmp.face)?;
    if l.b.signum() <= 0 {
        return Err(format!(
            "the {} face of chain `{}` does not rise with the counts",
            if cmp.face == Face::Hi { "hi" } else { "lo" },
            bind.chain
        ));
    }
    let max = (1u64 << bind.counts) - 1;
    let first = first_true(max, |c| rises_past(&l, op, cmp.k, c))?;
    Ok(if matches!(op, Op::Gt | Op::Ge) {
        match first {
            0 => Counts::Always,
            n if n > max => Counts::Never,
            n => Counts::AtLeast(n),
        }
    } else {
        match first {
            0 => Counts::Never,
            n if n > max => Counts::Always,
            n => Counts::Below(n),
        }
    })
}

/// For `>` and `>=` the comparison itself, for `<` and `<=` its negation: false up to a count and
/// true from it, since the line rises.
fn rises_past(l: &Affine, op: Op, k: &Exact, c: u64) -> Result<bool, String> {
    let x = at(l, c)?;
    Ok(match op {
        Op::Ge | Op::Lt => x >= *k,
        Op::Gt | Op::Le => x > *k,
    })
}

/// The first count in `0..=max` for which `up` holds, or `max + 1`; `up` is false then true.
fn first_true(max: u64, up: impl Fn(u64) -> Result<bool, String>) -> Result<u64, String> {
    let (mut lo, mut hi) = (0, max + 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if mid > max || up(mid)? {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Ok(lo)
}
