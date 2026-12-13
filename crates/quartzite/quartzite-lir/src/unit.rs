//! The `LIR@1` unit as a value: one type per line of the 29.5.7 grammar, field order is text order.

use regolith_diag::Symbol;

/// One `LIR@1` unit (IC-LIR). Field order is text order (29.5.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LirUnit {
    /// `unit <name>`.
    pub name: Symbol,
    /// `context <id>`.
    pub context: Symbol,
    /// `space` lines, in the order written.
    pub spaces: Vec<LirSpace>,
    /// `data` lines, in the order written (declaration order of LK4).
    pub data: Vec<LirData>,
    /// `fn` items, in the order written.
    pub fns: Vec<LirFn>,
    /// `bound` rows.
    pub bounds: Vec<BoundRow>,
    /// `range` rows.
    pub ranges: Vec<RangeRow>,
    /// `window` rows.
    pub windows: Vec<WindowRow>,
    /// `span` rows.
    pub spans: Vec<SpanRow>,
}

/// An instruction position `@<fn> b<k>.<i>` (IC-LIR).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstrRef {
    /// The function.
    pub func: Symbol,
    /// The block number `k`.
    pub block: u32,
    /// The line `i` of the block, from 0, the terminator included.
    pub line: u32,
}

/// A position `b<k>.<i>` inside a function named elsewhere on the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockLine {
    /// The block number `k`.
    pub block: u32,
    /// The line `i`.
    pub line: u32,
}

/// A 41.10a symbol a unit may call (IC-LIR).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignSym {
    /// The symbol.
    pub sym: Symbol,
    /// Parameter types.
    pub params: Vec<LirTy>,
    /// Result type; `None` is `void`.
    pub result: Option<LirTy>,
    /// The `bits` of the space its address lives in (LV13).
    pub space_bits: u8,
}

/// A type of `LIR@1` (29.5.1 Types).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LirTy {
    /// `i1`.
    I1,
    /// `i8`.
    I8,
    /// `i16`.
    I16,
    /// `i32`.
    I32,
    /// `i64`.
    I64,
    /// `f32`.
    F32,
    /// `f64`.
    F64,
}

/// `space <name> bits <n> [stack]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LirSpace {
    /// The space name.
    pub name: Symbol,
    /// 16 or 32 in this edition.
    pub bits: u8,
    /// The word `stack`.
    pub stack: bool,
}

/// `<kind>` of a `data` item (also the `Obj@1` section kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DataKind {
    /// `rodata`.
    Rodata,
    /// `data`.
    Data,
    /// `bss`.
    Bss,
    /// `noinit`.
    Noinit,
}

/// `<place>`: `default` or a placement class or region name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// `default`.
    Default,
    /// A placement class or a region.
    Named(Symbol),
}

/// One `<init>` of a `data` initialiser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Init {
    /// `hexbytes`.
    Bytes(Vec<u8>),
    /// `zero <n>`.
    Zero(u64),
    /// `addr @<sym> [+ <n>]`.
    Addr {
        /// The symbol.
        sym: Symbol,
        /// The `+ <n>`; 0 when absent.
        offset: u64,
    },
}

/// `data @<sym> <space> <kind> <place> [vectors] align <n> = <init> {, <init>}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LirData {
    /// The item symbol.
    pub sym: Symbol,
    /// The space.
    pub space: Symbol,
    /// The kind.
    pub kind: DataKind,
    /// The place.
    pub place: Place,
    /// The word `vectors`.
    pub vectors: bool,
    /// `align <n>`.
    pub align: u64,
    /// The initialiser, in order.
    pub init: Vec<Init>,
}

/// A value name `v<n>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Value(pub u32);

/// `v<n>: <ty>`: a parameter, or the result of an instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Param {
    /// The value.
    pub value: Value,
    /// Its type.
    pub ty: LirTy,
}

/// `slot s<k> <n> align <a>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// `k`.
    pub id: u32,
    /// Bytes.
    pub size: u64,
    /// Alignment.
    pub align: u64,
}

/// `fn @<sym>(..) -> <ty> | void [noreturn] [place <place>] { .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LirFn {
    /// The function symbol.
    pub sym: Symbol,
    /// The parameters (the values of `b0`).
    pub params: Vec<Param>,
    /// Result type; `None` is `void`.
    pub result: Option<LirTy>,
    /// The word `noreturn`.
    pub noreturn: bool,
    /// `place <place>`, when written.
    pub place: Option<Place>,
    /// Slots, before `b0`.
    pub slots: Vec<Slot>,
    /// Blocks `b0`, `b1`, .. in the order written.
    pub blocks: Vec<Block>,
}

/// `b<k>(<params>):` then instructions and one terminator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// `k`.
    pub id: u32,
    /// Block parameters.
    pub params: Vec<Param>,
    /// Instructions, in order.
    pub instrs: Vec<Instr>,
    /// The terminator.
    pub term: Terminator,
}

/// `[ v<n>: <ty> = ] <op>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    /// The result, exactly when the operation has one.
    pub result: Option<Param>,
    /// The operation.
    pub op: Op,
}

/// `b<k>(<args>)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// `k`.
    pub block: u32,
    /// Arguments.
    pub args: Vec<Value>,
}

/// A terminator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminator {
    /// `jump b<k>(..)`.
    Jump(Target),
    /// `br <c>, b<k>(..), b<m>(..)`.
    Br {
        /// The `i1` condition.
        cond: Value,
        /// Taken when `cond` is 1.
        then: Target,
        /// Taken when `cond` is 0.
        otherwise: Target,
    },
    /// `ret [<v>]`.
    Ret(Option<Value>),
    /// `trap #<n>`.
    Trap(u32),
}

/// Mode suffix of `add sub mul`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntMode {
    /// `.wrap`.
    Wrap,
    /// `.sat_s`.
    SatS,
    /// `.sat_u`.
    SatU,
    /// `.trap_s`.
    TrapS,
    /// `.trap_u`.
    TrapU,
}

/// `add sub mul`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArithOp {
    /// `add`.
    Add,
    /// `sub`.
    Sub,
    /// `mul`.
    Mul,
}

/// `udiv urem sdiv srem` (always `.trap`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DivOp {
    /// `udiv`.
    Udiv,
    /// `urem`.
    Urem,
    /// `sdiv`.
    Sdiv,
    /// `srem`.
    Srem,
}

/// `and or xor shl lshr ashr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShiftBitOp {
    /// `and`.
    And,
    /// `or`.
    Or,
    /// `xor`.
    Xor,
    /// `shl`.
    Shl,
    /// `lshr`.
    Lshr,
    /// `ashr`.
    Ashr,
}

/// `icmp.<pred>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IcmpPred {
    /// `eq`.
    Eq,
    /// `ne`.
    Ne,
    /// `ult`.
    Ult,
    /// `ule`.
    Ule,
    /// `slt`.
    Slt,
    /// `sle`.
    Sle,
}

/// `fcmp.<pred>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FcmpPred {
    /// `oeq`.
    Oeq,
    /// `one`.
    One,
    /// `olt`.
    Olt,
    /// `ole`.
    Ole,
    /// `uno`.
    Uno,
}

/// `fadd fsub fmul fdiv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatBinOp {
    /// `fadd`.
    Fadd,
    /// `fsub`.
    Fsub,
    /// `fmul`.
    Fmul,
    /// `fdiv`.
    Fdiv,
}

/// The one-operand operations of the grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    /// `not`.
    Not,
    /// `fneg`.
    Fneg,
    /// `fabs`.
    Fabs,
    /// `fsqrt`.
    Fsqrt,
    /// `zext`.
    Zext,
    /// `sext`.
    Sext,
    /// `trunc`.
    Trunc,
    /// `fcvt`.
    Fcvt,
    /// `bitcast`.
    Bitcast,
    /// `itof.s`.
    ItofS,
    /// `itof.u`.
    ItofU,
    /// `ftoi.sat_s`.
    FtoiSatS,
    /// `ftoi.sat_u`.
    FtoiSatU,
    /// `ftoi.trap_s`.
    FtoiTrapS,
    /// `ftoi.trap_u`.
    FtoiTrapU,
}

/// Access class of `load` and `store`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemClass {
    /// `plain`.
    Plain,
    /// `volatile`.
    Volatile,
    /// `mmio1`.
    Mmio1,
}

/// An operation (29.5.1 Operations; 29.5.7 `op`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// `iconst <sint>`: a decimal inside the result type, signed or unsigned reading.
    Iconst(i128),
    /// `fconst <hex>`: the IEEE 754 bit pattern.
    Fconst(u64),
    /// `addr @<sym> [+ <n>]`.
    Addr {
        /// The symbol.
        sym: Symbol,
        /// The `+ <n>`; 0 when absent.
        offset: u64,
    },
    /// `slot_addr s<k>`.
    SlotAddr(u32),
    /// `add sub mul` with a mode.
    Arith {
        /// The operation.
        op: ArithOp,
        /// The mode suffix.
        mode: IntMode,
        /// Left operand.
        a: Value,
        /// Right operand.
        b: Value,
        /// `site #<n>`: the panic site of an overflow; `Some` exactly for `.trap_s` and `.trap_u`.
        site: Option<u32>,
    },
    /// `udiv urem sdiv srem` `.trap`.
    Div {
        /// The operation.
        op: DivOp,
        /// Dividend.
        a: Value,
        /// Divisor.
        b: Value,
        /// `site #<n>`: the panic site of the trap.
        site: u32,
    },
    /// `and or xor shl lshr ashr`.
    Bits {
        /// The operation.
        op: ShiftBitOp,
        /// Left operand.
        a: Value,
        /// Right operand (the count of a shift).
        b: Value,
    },
    /// `icmp.<pred>`.
    Icmp {
        /// The predicate.
        pred: IcmpPred,
        /// Left operand.
        a: Value,
        /// Right operand.
        b: Value,
    },
    /// `fcmp.<pred>`.
    Fcmp {
        /// The predicate.
        pred: FcmpPred,
        /// Left operand.
        a: Value,
        /// Right operand.
        b: Value,
    },
    /// `fadd fsub fmul fdiv`.
    Float {
        /// The operation.
        op: FloatBinOp,
        /// Left operand.
        a: Value,
        /// Right operand.
        b: Value,
    },
    /// A one-operand operation.
    Unary {
        /// The operation.
        op: UnaryOp,
        /// The operand.
        a: Value,
        /// `site #<n>`: the panic site of the trap; `Some` exactly for `ftoi.trap_s` and
        /// `ftoi.trap_u`.
        site: Option<u32>,
    },
    /// `select <c>, <a>, <b>`.
    Select {
        /// The `i1` condition.
        cond: Value,
        /// Chosen when `cond` is 1.
        a: Value,
        /// Chosen when `cond` is 0.
        b: Value,
    },
    /// `load <space> <class> <addr>`.
    Load {
        /// The space.
        space: Symbol,
        /// The class.
        class: MemClass,
        /// The address.
        addr: Value,
    },
    /// `store <space> <class> <addr>, <v>`.
    Store {
        /// The space.
        space: Symbol,
        /// The class.
        class: MemClass,
        /// The address (first value).
        addr: Value,
        /// The stored value.
        value: Value,
    },
    /// `call @<fn>(<args>)`.
    Call {
        /// The callee.
        callee: Symbol,
        /// Arguments.
        args: Vec<Value>,
    },
    /// `call_set [@a, ..] <v>(<args>) miss #<n>`.
    CallSet {
        /// The closed target set, in the order written.
        targets: Vec<Symbol>,
        /// The address value called.
        callee: Value,
        /// Arguments.
        args: Vec<Value>,
        /// The panic site of a miss.
        miss: u32,
    },
    /// `mask_raise <level>`.
    MaskRaise(u32),
    /// `mask_restore <v>`.
    MaskRestore(Value),
    /// `wait`.
    Wait,
    /// `sp_set <v>`.
    SpSet(Value),
    /// `barrier`.
    Barrier,
}

/// The bound of a `bound` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundKind {
    /// `<n>`: back edges per entry.
    Count(u64),
    /// `unbounded` (LV11: `noreturn` functions only).
    Unbounded,
    /// `extent <region>.<kind> <step>` (LV14: startup unit only).
    Extent {
        /// The region.
        region: Symbol,
        /// The kind.
        kind: DataKind,
        /// 1, 2 or 4.
        step: u64,
    },
}

/// `bound @<fn> b<k> ..`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundRow {
    /// The function.
    pub func: Symbol,
    /// The loop header block.
    pub block: u32,
    /// The bound.
    pub bound: BoundKind,
}

/// `range @<fn> <v> <lo>..=<hi>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeRow {
    /// The function.
    pub func: Symbol,
    /// The value.
    pub value: Value,
    /// Lower bound, inclusive.
    pub lo: i128,
    /// Upper bound, inclusive.
    pub hi: i128,
}

/// `sequence` or `const_time`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowKind {
    /// `sequence`.
    Sequence,
    /// `const_time`.
    ConstTime,
}

/// `window @<fn> w<n> <kind> b<k>.<i> ..= b<m>.<j>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowRow {
    /// The function.
    pub func: Symbol,
    /// `n`.
    pub id: u32,
    /// The kind.
    pub kind: WindowKind,
    /// First instruction.
    pub from: BlockLine,
    /// Last instruction, inclusive.
    pub to: BlockLine,
}

/// The position of a `span` row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SpanPos {
    /// `<path>:<line>:<col>`.
    Source {
        /// Workspace-relative path.
        path: String,
        /// Line.
        line: u32,
        /// Column.
        col: u32,
    },
    /// `generated(<service>)`.
    Generated(Symbol),
}

/// `span @<fn> b<k>.<i> <pos>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanRow {
    /// The function.
    pub func: Symbol,
    /// The instruction.
    pub at: BlockLine,
    /// The position.
    pub pos: SpanPos,
}
