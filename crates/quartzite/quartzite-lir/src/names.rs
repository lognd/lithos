//! The canonical spelling of each closed enum of the unit: one table per enum gives its `Display`
//! and the list of its values, so the printer writes a spelling and the parser reads it back from
//! the same source (29.5.7 Grammar).

use core::fmt;

/// An enum with a canonical spelling (its `Display`) and a list of every value.
pub trait Named: Copy + fmt::Display + 'static {
    /// Every value; where one spelling is a prefix of another the longer comes first.
    const ALL: &'static [Self];

    /// The value spelled exactly `s`.
    #[must_use]
    fn from_name(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.to_string() == s)
    }
}

/// `named_enum!(Ty { Variant => "spelling", .. })`: the `Display` and [`Named`] of a closed enum.
#[macro_export]
macro_rules! named_enum {
    ($ty:ty { $($v:ident => $s:literal),+ $(,)? }) => {
        impl ::core::fmt::Display for $ty {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(match self { $(Self::$v => $s),+ })
            }
        }

        impl $crate::Named for $ty {
            const ALL: &'static [Self] = &[$(Self::$v),+];
        }
    };
}

use crate::interp::SectionKind;
use crate::unit::{
    ArithOp, DataKind, DivOp, FcmpPred, FloatBinOp, IcmpPred, IntMode, LirTy, MemClass, ShiftBitOp,
    UnaryOp, WindowKind,
};

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(LirTy {
    I16 => "i16",
    I1 => "i1",
    I8 => "i8",
    I32 => "i32",
    I64 => "i64",
    F32 => "f32",
    F64 => "f64",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(DataKind {
    Rodata => "rodata",
    Data => "data",
    Bss => "bss",
    Noinit => "noinit",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(SectionKind {
    Vectors => "vectors",
    Code => "code",
    Rodata => "rodata",
    Data => "data",
    Bss => "bss",
    Noinit => "noinit",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(ArithOp {
    Add => "add",
    Sub => "sub",
    Mul => "mul",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(IntMode {
    Wrap => "wrap",
    SatS => "sat_s",
    SatU => "sat_u",
    TrapS => "trap_s",
    TrapU => "trap_u",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(DivOp {
    Udiv => "udiv",
    Urem => "urem",
    Sdiv => "sdiv",
    Srem => "srem",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(ShiftBitOp {
    And => "and",
    Or => "or",
    Xor => "xor",
    Shl => "shl",
    Lshr => "lshr",
    Ashr => "ashr",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(IcmpPred {
    Eq => "eq",
    Ne => "ne",
    Ult => "ult",
    Ule => "ule",
    Slt => "slt",
    Sle => "sle",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(FcmpPred {
    Oeq => "oeq",
    One => "one",
    Olt => "olt",
    Ole => "ole",
    Uno => "uno",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(FloatBinOp {
    Fadd => "fadd",
    Fsub => "fsub",
    Fmul => "fmul",
    Fdiv => "fdiv",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(UnaryOp {
    Not => "not",
    Fneg => "fneg",
    Fabs => "fabs",
    Fsqrt => "fsqrt",
    Zext => "zext",
    Sext => "sext",
    Trunc => "trunc",
    Fcvt => "fcvt",
    Bitcast => "bitcast",
    ItofS => "itof.s",
    ItofU => "itof.u",
    FtoiSatS => "ftoi.sat_s",
    FtoiSatU => "ftoi.sat_u",
    FtoiTrapS => "ftoi.trap_s",
    FtoiTrapU => "ftoi.trap_u",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(MemClass {
    Plain => "plain",
    Volatile => "volatile",
    Mmio1 => "mmio1",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(WindowKind {
    Sequence => "sequence",
    ConstTime => "const_time",
});
