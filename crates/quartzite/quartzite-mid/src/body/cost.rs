//! The cycle estimate of a masked region (21.1, 27.4; decisions N14-Q214, N14-L468): the LIR
//! operations of the region priced by the rows of the architecture's `instructions` record. The
//! native backend keeps every value in a stack slot, so an operation is its operand loads, its
//! one instruction and the store of its result; the rows `ldr`, `str`, `alu`, `b`, `mrs` and
//! `msr` are the Thumb instructions of that shape (the others are `muls`, `sdiv` and `udiv`).
//! An operation class with no row has no estimate: the region prints `estimate: none (<class> has
//! no cost in <arch>)` and is never refused for it. The numbers are an estimate (grade
//! `estimated`), not a bound.

use quartzite_lir::{ArithOp, DivOp, Instr, Op, Symbol, Terminator, UnaryOp};
use regolith_num::Exact;

/// The cycle rows of the architecture and the core clock (IC-QZ bump N14-L468, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cost {
    /// The `isa` of the architecture, for a message.
    pub arch: String,
    /// The rows of the `instructions` record: name, least and greatest cycles.
    pub rows: Vec<(Symbol, u32, u32)>,
    /// The core clock in hertz, when the board states one.
    pub sysclk_hz: Option<Exact>,
}

/// The cycle interval of a region, or the class that has no row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estimate {
    /// Least and greatest cycles over the paths of the region.
    Cycles(u64, u64),
    /// An operation class with no row in the architecture.
    None(String),
}

/// A cost: `Ok` of an interval or `Err` of the class with no row.
type Priced = Result<(u64, u64), String>;

impl Cost {
    /// A model with no row and no clock: every region has no estimate.
    #[must_use]
    pub fn none() -> Self {
        Cost {
            arch: String::new(),
            rows: Vec::new(),
            sysclk_hz: None,
        }
    }

    fn row(&self, name: &str) -> Priced {
        self.rows
            .iter()
            .find(|(r, ..)| r.as_str() == name)
            .map(|(_, lo, hi)| (u64::from(*lo), u64::from(*hi)))
            .ok_or_else(|| name.to_owned())
    }

    /// `loads` `ldr` rows, the row `main` (or none), and `stores` `str` rows.
    fn shape(&self, loads: u64, main: Option<&str>, stores: u64) -> Priced {
        let (mut lo, mut hi) = (0, 0);
        let mut add = |c: Priced, n: u64| -> Result<(), String> {
            let (l, h) = c?;
            lo += l * n;
            hi += h * n;
            Ok(())
        };
        if loads > 0 {
            add(self.row("ldr"), loads)?;
        }
        if let Some(m) = main {
            add(self.row(m), 1)?;
        }
        if stores > 0 {
            add(self.row("str"), stores)?;
        }
        Ok((lo, hi))
    }

    /// The price of one operation.
    fn op(&self, op: &Op, has_result: bool) -> Priced {
        let r = u64::from(has_result);
        match op {
            Op::Iconst(_) | Op::Addr { .. } | Op::SlotAddr(_) => self.shape(0, Some("alu"), r),
            Op::Arith {
                op: ArithOp::Mul,
                mode: quartzite_lir::IntMode::Wrap,
                ..
            } => self.shape(2, Some("muls"), r),
            Op::Arith {
                mode: quartzite_lir::IntMode::Wrap,
                ..
            }
            | Op::Bits { .. }
            | Op::Icmp { .. } => self.shape(2, Some("alu"), r),
            Op::Arith { .. } => Err("arith with a saturating or trapping mode".to_owned()),
            Op::Div {
                op: DivOp::Sdiv, ..
            } => self.shape(2, Some("sdiv"), r),
            Op::Div {
                op: DivOp::Udiv, ..
            } => self.shape(2, Some("udiv"), r),
            Op::Div { .. } => Err("rem".to_owned()),
            Op::Unary { op: u, .. } => match u {
                UnaryOp::Not
                | UnaryOp::Zext
                | UnaryOp::Sext
                | UnaryOp::Trunc
                | UnaryOp::Bitcast => self.shape(1, Some("alu"), r),
                _ => Err("float conversion".to_owned()),
            },
            Op::Select { .. } => {
                let (l, h) = self.shape(3, None, r)?;
                let (al, ah) = self.row("alu")?;
                Ok((l + 2 * al, h + 2 * ah))
            }
            Op::Load { .. } => self.shape(2, None, r),
            Op::Store { .. } => self.shape(3, None, 0),
            Op::MaskRaise(_) => {
                let (ml, mh) = self.row("mrs")?;
                let (sl, sh) = self.row("msr")?;
                let (cl, ch) = self.row("alu")?;
                let (tl, th) = self.row("str")?;
                Ok((ml + sl + cl + tl, mh + sh + ch + th))
            }
            Op::MaskRestore(_) => self.shape(1, Some("msr"), 0),
            Op::Fconst(_) | Op::Fcmp { .. } | Op::Float { .. } => Err("float".to_owned()),
            Op::Call { .. } | Op::CallSet { .. } => Err("call".to_owned()),
            Op::Wait => Err("wait".to_owned()),
            Op::SpSet(_) | Op::Barrier => Err("barrier".to_owned()),
        }
    }

    /// The price of a terminator.
    fn term(&self, t: &Terminator) -> Priced {
        match t {
            Terminator::Jump(_) | Terminator::Ret(_) => self.row("b"),
            Terminator::Br { .. } => {
                let (ll, lh) = self.shape(1, Some("alu"), 0)?;
                let (bl, bh) = self.row("b")?;
                Ok((ll + bl, lh + bh))
            }
            Terminator::Trap(_) => Err("trap".to_owned()),
        }
    }

    /// The sum of the prices of `instrs`.
    fn instrs(&self, instrs: &[Instr]) -> Priced {
        let (mut lo, mut hi) = (0, 0);
        for i in instrs {
            let (l, h) = self.op(&i.op, i.result.is_some())?;
            lo += l;
            hi += h;
        }
        Ok((lo, hi))
    }

    /// The cycle interval of a masked region: `first` is the part of the block the raise ended
    /// (its lines, and its terminator when the region branched), `later` the blocks the region
    /// made, in order, each with its terminator (`None` for the block the region ends in, whose
    /// lines are those before the restore). The least end takes what every path executes (the
    /// first block's tail and the last block's head); the greatest end takes every line.
    pub(super) fn region(
        &self,
        first: (&[Instr], Option<&Terminator>),
        later: &[(&[Instr], Option<&Terminator>)],
    ) -> Estimate {
        let part = |(is, t): (&[Instr], Option<&Terminator>)| -> Priced {
            let mut c = self.instrs(is)?;
            if let Some(t) = t {
                let (l, h) = self.term(t)?;
                c = (c.0 + l, c.1 + h);
            }
            Ok(c)
        };
        let go = || -> Priced {
            let (mut lo, mut hi) = part(first)?;
            if let Some((last, mid)) = later.split_last() {
                for b in mid {
                    hi += part(*b)?.1;
                }
                let (l, h) = part(*last)?;
                lo += l;
                hi += h;
            }
            Ok((lo, hi))
        };
        match go() {
            Ok((lo, hi)) => Estimate::Cycles(lo, hi),
            Err(c) => Estimate::None(c),
        }
    }
}
