//! Stage 9: the binary verifier (29.5.3). Takes the image, its annotation and the `mc` table; no
//! `Obj` and no backend id (AN1).
//!
//! What is read from the annotation and what is re-derived (AN5). Trusted: row boundaries, `bound`
//! values, `calls` target sets (a set of more than one, or any set at an indirect call), the function
//! list (named through `rows @<fn>`). Re-derived from the image bytes: every
//! instruction (decoded with the table, never taken from a row), every branch target, the
//! control-flow graph and its loops (AN6, `bound` rows are compared against it, never used to build
//! it), and each frame (AN4, `frame_bytes` is compared, never used). Whatever cannot be verified is
//! a defect: an unknown row, a word outside an executable segment, a stack-pointer write of unknown
//! value, a veneer row (no veneer shape exists in slice 1, 29.5.7).

use std::collections::{BTreeMap, BTreeSet};

mod layout;

use quartzite_lir::{AddressMap, Symbol};
use quartzite_mc::{Decoded, McInstr, McTable, decode};
use quartzite_obj::{AnnBlock, AnnFn, AnnRowKind, Annotation, BlockEnd, Provenance};
use regolith_hash::sha256;

/// The causes of an AN3 refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An3 {
    /// An undecodable word.
    Undecodable,
    /// A branch that leaves a row other than at its end.
    BranchLeavesRow,
    /// A direct branch target that is no `block` start, no `veneer` start and no `calls` target.
    TargetNotAStart,
    /// A row whose last instruction does not match its `end`.
    EndMismatch,
    /// An indirect branch OB4 does not admit.
    IndirectBranch,
    /// A PC-relative load outside a `pool` row of the same function.
    PoolLoadOutsidePool,
    /// A branch into a `pool` or `pad` row.
    BranchIntoPoolOrPad,
}

/// The causes of an AN6 refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An6 {
    /// A loop whose header has no `bound` row.
    LoopWithoutBound,
    /// An irreducible graph.
    Irreducible,
    /// A `bound` on a block that heads no loop.
    BoundOnNonLoop,
}

/// The causes of an AN7 refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An7 {
    /// sha256 of the image bytes is not `Annotation.image`.
    HashMismatch,
    /// The bytes are not an ELF image of the form 29.5.7 gives.
    NotElf,
}

/// The causes of an AN8 refusal (the vector table, N14-L523).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An8 {
    /// The `vectors` segment is shorter than the table the build plan names.
    TableShort,
    /// The table address does not meet the alignment of `Q82102 vector_table_misaligned`.
    TableMisaligned,
    /// Word 0 is not `__lk.stack.hi`, or that address is in no RAM region.
    StackWord,
    /// Word 1 is not the Thumb address of the first `block` row of the reset function.
    ResetWord,
    /// A word is not the Thumb address of the root function its slot names.
    HandlerWord,
    /// The table does not start at the boot fetch address the build names.
    TableMisplaced,
    /// A zero word in the `NMI` or `HardFault` word (never admitted: a fault would fetch 0 and lock up).
    FaultWordZero,
    /// A zero word while `unbound_vector_trap` is no name of `Built.unchecked`.
    ZeroWord,
    /// A non-zero word in a slot that names no handler.
    UnnamedWord,
}

/// The causes of an AN9 refusal (the reset path, N14-L523).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An9 {
    /// The reset function has no first `block` row, or a defect of AN2, AN3 or AN6 hides its graph:
    /// not reported here; this cause is the reset function missing from the annotation.
    NoResetFunction,
    /// The `early` call is missing where the build plan names one.
    EarlyMissing,
    /// The init loops are not those of the build plan (count, or an order the plan does not state).
    InitLoops,
    /// An init loop's `bound` differs from the words of its extent.
    InitBound,
    /// No `calls` row of the reset function names the `entry` function, after the init loops.
    EntryMissing,
    /// No idle loop (a loop whose header carries `bound .. unbounded`) ends the reset function.
    IdleMissing,
    /// An instruction reached before the first init loop loads from a `data`, `bss` or `noinit`
    /// extent (the static counterpart of LI6).
    LoadBeforeInit,
    /// A load before the first init loop whose address the scan cannot decide (fail closed).
    AddressUnknown,
}

/// The causes of an AN10 refusal (segments, N14-L523).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An10 {
    /// A `PT_LOAD` segment lies inside no one region of the region table.
    NoRegion,
    /// Two segments overlap.
    Overlap,
    /// The load image of a `data` extent lies outside the region `copy(.data, from:)` names.
    DataLoadRegion,
    /// A segment has the execute flag outside a region the table gives `code`.
    ExecOutsideCode,
}

/// The causes of an AN11 refusal (RAM extents, N14-L523).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum An11 {
    /// Two extents overlap.
    Overlap,
    /// An extent lies inside no one RAM region.
    NotInRam,
    /// A `lo` or `hi` is not a multiple of `extent_align`.
    Misaligned,
}

/// One compiler defect stage 9 finds.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyDefect {
    /// An executable byte in no `blocks` row and no foreign extent (`Q94421 image_object_unprovenanced`).
    AN2 {
        /// The byte.
        addr: u64,
    },
    /// A decode or control-flow defect.
    AN3 {
        /// Where.
        addr: u64,
        /// Why.
        why: An3,
    },
    /// The frame read from the image differs from `frame_bytes`.
    AN4 {
        /// The function.
        func: Symbol,
        /// The frame read.
        read: u32,
        /// The frame stated.
        stated: u32,
    },
    /// A loop-shape defect.
    AN6 {
        /// The function.
        func: Symbol,
        /// Why.
        why: An6,
    },
    /// The image is not the one the annotation names, or cannot be read; the only defect of its
    /// run (no other rule is evaluated).
    AN7 {
        /// Why.
        why: An7,
    },
    /// The vector table (N14-L523).
    AN8 {
        /// The word index, or `None` for the table as a whole.
        word: Option<u32>,
        /// Why.
        why: An8,
    },
    /// The reset path (N14-L523).
    AN9 {
        /// The address of the instruction or of the missing step.
        addr: u64,
        /// Why.
        why: An9,
    },
    /// The segments (N14-L523).
    AN10 {
        /// The first address of the segment.
        addr: u64,
        /// Why.
        why: An10,
    },
    /// The RAM extents (N14-L523).
    AN11 {
        /// The extent (`<region>.<kind>` or `stack`).
        extent: String,
        /// Why.
        why: An11,
    },
}

impl VerifyDefect {
    /// The line of N14-L522 after its fixed prefix: `<rule> <what>`.
    #[must_use]
    pub fn what(&self) -> String {
        match self {
            VerifyDefect::AN2 { addr } => {
                format!("AN2 unprovenanced executable byte at {addr:#010x}")
            }
            VerifyDefect::AN3 { addr, why } => format!("AN3 {why:?} at {addr:#010x}"),
            VerifyDefect::AN4 { func, read, stated } => {
                format!("AN4 frame of {func} read {read}, stated {stated}")
            }
            VerifyDefect::AN6 { func, why } => format!("AN6 {why:?} in {func}"),
            VerifyDefect::AN7 { why } => format!("AN7 {why:?}"),
            VerifyDefect::AN8 { word: Some(w), why } => format!("AN8 {why:?} at vector word {w}"),
            VerifyDefect::AN8 { word: None, why } => format!("AN8 {why:?} for the vector table"),
            VerifyDefect::AN9 { addr, why } => format!("AN9 {why:?} at {addr:#010x}"),
            VerifyDefect::AN10 { addr, why } => {
                format!("AN10 {why:?} for the segment at {addr:#010x}")
            }
            VerifyDefect::AN11 { extent, why } => format!("AN11 {why:?} for extent {extent}"),
        }
    }
}

/// A verified image and what was trusted (AN5): what a grade line must name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedImage {
    /// The trusted rows.
    pub trusted_rows: Vec<Symbol>,
    /// The checks of AN8 to AN11 that ran and passed (`image self-check: <n> checks`); 0 when no
    /// [`ImageFacts`] were given.
    pub checks: u32,
}

/// One region of the region table the linker read, as stage 9 reads it (29.5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRegion {
    /// The region name.
    pub name: Symbol,
    /// First address.
    pub lo: u64,
    /// One past the last address.
    pub hi: u64,
    /// The region holds code (its `caps` has the execute capability).
    pub code: bool,
    /// The region is RAM (its `caps` has the write capability).
    pub ram: bool,
}

/// One `init:` step of the `runtime` block, as the reset path of AN9 reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInit {
    /// `copy(.data, from:)` when set, else `zero(.bss)`.
    pub copy: bool,
    /// The region the extent runs in.
    pub region: Symbol,
}

/// What AN8 to AN11 read besides the image and the annotation (N14-L523): the region table the
/// linker read, the address map (LK8) and the build plan of the startup unit. The facts come from
/// the build, never from the image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFacts {
    /// The region table.
    pub regions: Vec<ImageRegion>,
    /// The address map of the link.
    pub map: AddressMap,
    /// The vector slots after the stack-pointer word; slot 0 is the reset function. `None` is an
    /// unused slot.
    pub vectors: Vec<Option<Symbol>>,
    /// The early phase (29.5.5), where the plan names one.
    pub early: Option<Symbol>,
    /// The park function of a failed identity read, where the plan names one.
    pub park: Option<Symbol>,
    /// The entry function.
    pub entry: Symbol,
    /// The init steps, in order.
    pub init: Vec<ImageInit>,
    /// The region `copy(.data, from:)` names (the load image of `data`).
    pub data_load: Symbol,
    /// `extent_align` of the architecture (LK8).
    pub extent_align: u64,
    /// The names of `Built.unchecked`.
    pub unchecked: Vec<String>,
    /// The address the core fetches the table from at reset, where the build knows it.
    pub boot_fetch: Option<u64>,
}

// ---------------------------------------------------------------------------------------------
// The image form (29.5.7, AN7).

const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const ET_EXEC: u16 = 2;

/// One loadable segment with file bytes.
#[derive(Debug, Clone, Copy)]
struct Seg {
    va: u64,
    off: usize,
    len: u64,
    /// `p_memsz`: the bytes the loader maps (zero-filled past `len`).
    mem: u64,
    exec: bool,
}

/// The parsed image: its bytes and loadable segments.
struct Image<'a> {
    bytes: &'a [u8],
    segs: Vec<Seg>,
}

impl Image<'_> {
    /// The byte at `addr` of an executable segment.
    fn exec_byte(&self, addr: u64) -> Option<u8> {
        let s = self
            .segs
            .iter()
            .find(|s| s.exec && addr >= s.va && addr - s.va < s.len)?;
        let o = s.off.checked_add(usize::try_from(addr - s.va).ok()?)?;
        self.bytes.get(o).copied()
    }

    fn exec_u16(&self, addr: u64) -> Option<u16> {
        Some(u16::from_le_bytes([
            self.exec_byte(addr)?,
            self.exec_byte(addr.checked_add(1)?)?,
        ]))
    }
}

fn rd16(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        b.get(o..o.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn rd32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(o..o.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// The ELF machine of a table's architecture; `None` for a table stage 9 has no image form for.
fn machine_of(table: &McTable) -> Option<u16> {
    match table.name().as_str() {
        "thumb" => Some(40), // EM_ARM
        "avr" => Some(83),   // EM_AVR
        _ => None,
    }
}

/// Every table the header declares must lie inside the file; segments must not overlap.
fn parse_elf<'a>(elf: &'a [u8], table: &McTable) -> Option<Image<'a>> {
    if elf.len() < 52 || elf[..4] != [0x7f, b'E', b'L', b'F'] {
        return None;
    }
    // ELFCLASS32, ELFDATA2LSB, EV_CURRENT.
    if elf[4] != 1 || elf[5] != 1 || elf[6] != 1 {
        return None;
    }
    if rd16(elf, 0x10)? != ET_EXEC || rd16(elf, 0x12)? != machine_of(table)? {
        return None;
    }
    let len = elf.len() as u64;
    let in_file = |off: u64, size: u64| off.checked_add(size).is_some_and(|e| e <= len);

    let phoff = u64::from(rd32(elf, 0x1c)?);
    let shoff = u64::from(rd32(elf, 0x20)?);
    let phentsize = u64::from(rd16(elf, 0x2a)?);
    let phnum = u64::from(rd16(elf, 0x2c)?);
    let shentsize = u64::from(rd16(elf, 0x2e)?);
    let shnum = u64::from(rd16(elf, 0x30)?);
    if phnum == 0 || phentsize < 32 || !in_file(phoff, phentsize * phnum) {
        return None;
    }
    if shnum > 0 && (shentsize < 40 || !in_file(shoff, shentsize * shnum)) {
        return None;
    }

    let mut segs = Vec::new();
    for i in 0..phnum {
        let p = usize::try_from(phoff + i * phentsize).ok()?;
        if rd32(elf, p)? != PT_LOAD {
            continue;
        }
        let off = u64::from(rd32(elf, p + 4)?);
        let va = u64::from(rd32(elf, p + 8)?);
        let filesz = u64::from(rd32(elf, p + 16)?);
        let memsz = u64::from(rd32(elf, p + 20)?);
        let flags = rd32(elf, p + 24)?;
        if memsz < filesz || !in_file(off, filesz) || va.checked_add(memsz)? > 1 << 32 {
            return None;
        }
        if filesz > 0 {
            segs.push(Seg {
                va,
                off: usize::try_from(off).ok()?,
                len: filesz,
                mem: memsz,
                exec: flags & PF_X != 0,
            });
        }
    }
    if segs.is_empty() {
        return None;
    }
    // Each placed byte lies in exactly one segment.
    let mut by_addr: Vec<Seg> = segs.clone();
    by_addr.sort_by_key(|s| s.va);
    if by_addr.windows(2).any(|w| w[0].va + w[0].len > w[1].va) {
        return None;
    }
    Some(Image { bytes: elf, segs })
}

// ---------------------------------------------------------------------------------------------
// Decoding a row.

/// What an instruction does to control flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    /// No control flow (a call returns here too).
    Plain,
    /// A direct branch (`b`, `b_cond`).
    Branch { target: u64, cond: bool },
    /// A call: `bl` with its target, `blx_r` with none.
    Call { target: Option<u64> },
    /// A return shape (`bx lr`, `pop` with `pc`).
    Ret,
    /// `udf`.
    Trap { imm: i64 },
    /// Any other write of `pc`.
    Indirect,
    /// A PC-relative load of the word at `at`.
    PoolLoad { at: u64 },
}

/// What an instruction does to the stack pointer (depth grows downward from entry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sp {
    Delta(i64),
    Unknown,
}

#[derive(Debug, Clone, Copy)]
struct Ins {
    addr: u64,
    flow: Flow,
    sp: Sp,
    eff: Eff,
}

/// What an instruction does to the general registers, as far as AN9 follows constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Eff {
    /// Writes no general register (a store, a compare, a branch, `wfi`, ..).
    Keep,
    /// `movs rd, #imm`.
    MovImm {
        rd: u8,
        imm: u32,
    },
    /// `ldr rt, [pc, #..]` (the word is read from the pool, see `Flow::PoolLoad`).
    Pool {
        rt: u8,
    },
    /// `ldr`/`ldrb rt, [rn, #off]` of `bytes` bytes.
    Load {
        rt: u8,
        rn: u8,
        off: u32,
        bytes: u8,
    },
    /// `adds rd, rn, rm`: an address built from a constant and a value the scan cannot follow.
    Add {
        rd: u8,
        rn: u8,
        rm: u8,
    },
    /// `str rt, [sp, #4*slot]` and `ldr rt, [sp, #4*slot]`: a spill and its reload.
    SpStore {
        rt: u8,
        slot: u32,
    },
    SpLoad {
        rt: u8,
        slot: u32,
    },
    /// `sp` moves: spilled slots no longer line up.
    SpMove,
    /// `pop`: writes the registers of `mask` and moves `sp`.
    PopSp {
        mask: u16,
    },
    /// A row that writes only the registers of `mask` (bit k: `rk`).
    Write {
        mask: u16,
    },
    /// Anything else: every constant is forgotten.
    Other,
}

/// The register effect of a decoded instruction.
fn eff_of(i: &McInstr) -> Eff {
    let op = |n: &str| i.operands.get(&Symbol::new(n)).copied();
    let reg = |n: &str| op(n).and_then(|v| u8::try_from(v).ok());
    let imm = |n: &str| op(n).and_then(|v| u32::try_from(v).ok());
    let reg_imm = |r: &str, m: &str| reg(r).zip(imm(m));
    match i.row.as_str() {
        "movs_i8" => reg_imm("rd", "imm8").map_or(Eff::Other, |(rd, imm)| Eff::MovImm { rd, imm }),
        "ldr_pc" => reg("rt").map_or(Eff::Other, |rt| Eff::Pool { rt }),
        "ldr_i5" | "ldrb_i5" => {
            let bytes: u8 = if i.row.as_str() == "ldr_i5" { 4 } else { 1 };
            match (reg("rt"), reg("rn"), imm("imm5")) {
                (Some(rt), Some(rn), Some(off)) => Eff::Load {
                    rt,
                    rn,
                    off: off * u32::from(bytes),
                    bytes,
                },
                _ => Eff::Other,
            }
        }
        "pop" => op("regs").map_or(Eff::Other, |m| Eff::PopSp {
            mask: u16::try_from(m & 0xff).unwrap_or(0),
        }),
        "str_sp" => {
            reg_imm("rt", "imm8").map_or(Eff::SpMove, |(rt, slot)| Eff::SpStore { rt, slot })
        }
        "ldr_sp" => reg_imm("rt", "imm8").map_or(Eff::Other, |(rt, slot)| Eff::SpLoad { rt, slot }),
        "add_sp_i7" | "sub_sp_i7" | "push" => Eff::SpMove,
        "str_i5" | "strb_i5" | "cmp_i8" | "cmp_r" | "nop" | "wfi" | "cpsid_i" | "cpsie_i"
        | "msr" | "b" | "b_cond" | "udf" => Eff::Keep,
        "adds_r" => match (reg("rd"), reg("rn"), reg("rm")) {
            (Some(rd), Some(rn), Some(rm)) => Eff::Add { rd, rn, rm },
            _ => Eff::Other,
        },
        "adds_i8" | "subs_i8" | "subs_r" | "ands" | "orrs" | "eors" | "mvns" | "lsls_i5"
        | "lsrs_i5" | "asrs_i5" | "muls" | "sdiv" | "udiv" | "adcs" | "sbcs" | "smull"
        | "smlal" | "mrs" | "mov_r" => {
            let mut mask = 0u16;
            for n in ["rd", "rdn", "rdlo", "rdhi", "rt"] {
                if let Some(r) = reg(n) {
                    mask |= 1 << (r & 15);
                }
            }
            if mask == 0 {
                Eff::Other
            } else {
                Eff::Write { mask }
            }
        }
        _ => Eff::Other,
    }
}

/// Rows of the Thumb table of slice 1 that neither branch nor touch the stack pointer.
const PLAIN_ROWS: [&str; 33] = [
    "movs_i8", "adds_i8", "subs_i8", "adds_r", "subs_r", "cmp_i8", "cmp_r", "ands", "orrs", "eors",
    "mvns", "lsls_i5", "lsrs_i5", "asrs_i5", "ldr_i5", "str_i5", "ldrb_i5", "strb_i5", "ldr_sp",
    "str_sp", "wfi", "cpsid_i", "cpsie_i", "nop", "muls", "sdiv", "udiv", "adcs", "sbcs", "smull",
    "smlal", "mrs", "msr",
];
/// Target of a branch field: the address plus 4 plus twice the field (29.5.7).
fn rel(addr: u64, field: i64) -> Option<u64> {
    addr.checked_add(4)?
        .checked_add_signed(field.checked_mul(2)?)
}

fn words_bytes(n: i64, extra: i64) -> i64 {
    4 * (i64::from(u8::try_from(n).map_or(0, u8::count_ones)) + extra)
}

/// The meaning of a decoded instruction; `None` for a row stage 9 cannot reason about.
fn classify(addr: u64, i: &McInstr) -> Option<(Flow, Sp)> {
    let op = |n: &str| i.operands.get(&Symbol::new(n)).copied();
    let none = Sp::Delta(0);
    Some(match i.row.as_str() {
        "b" => (
            Flow::Branch {
                target: rel(addr, op("imm11")?)?,
                cond: false,
            },
            none,
        ),
        "b_cond" => (
            Flow::Branch {
                target: rel(addr, op("imm8")?)?,
                cond: true,
            },
            none,
        ),
        "bl" => (
            Flow::Call {
                target: Some(rel(addr, op("imm24")?)?),
            },
            none,
        ),
        "blx_r" => {
            op("rm")?;
            (Flow::Call { target: None }, none)
        }
        "bx" => (
            if op("rm")? == 14 {
                Flow::Ret
            } else {
                Flow::Indirect
            },
            none,
        ),
        "push" => (Flow::Plain, Sp::Delta(words_bytes(op("regs")?, op("lr")?))),
        "pop" => {
            let pc = op("pc")?;
            let d = Sp::Delta(-words_bytes(op("regs")?, pc));
            (if pc == 1 { Flow::Ret } else { Flow::Plain }, d)
        }
        "sub_sp_i7" => (Flow::Plain, Sp::Delta(4 * op("imm7")?)),
        "add_sp_i7" => (Flow::Plain, Sp::Delta(-4 * op("imm7")?)),
        "mov_r" => match op("rd")? {
            15 => (Flow::Indirect, none),
            13 => (Flow::Plain, Sp::Unknown),
            _ => (Flow::Plain, none),
        },
        "udf" => (Flow::Trap { imm: op("imm8")? }, none),
        "ldr_pc" => {
            let base = addr.checked_add(4)? & !3;
            let at = base.checked_add(u64::try_from(op("imm8")?.checked_mul(4)?).ok()?)?;
            (Flow::PoolLoad { at }, none)
        }
        r if PLAIN_ROWS.contains(&r) => (Flow::Plain, none),
        _ => return None,
    })
}

/// One decode position of a row: an instruction, or an undecodable word.
#[derive(Debug, Clone, Copy)]
enum Slot {
    Ok(Ins),
    Bad(u64),
}

fn slot_addr(s: &Slot) -> u64 {
    match s {
        Slot::Ok(i) => i.addr,
        Slot::Bad(a) => *a,
    }
}

/// Decode one row with the table, within the row's bytes only.
fn decode_row(img: &Image<'_>, table: &McTable, row: &AnnBlock) -> Vec<Slot> {
    if row.size == 0 || !row.size.is_multiple_of(2) || !row.addr.is_multiple_of(2) {
        return vec![Slot::Bad(row.addr)];
    }
    let mut words = Vec::new();
    let mut a = row.addr;
    let end = row.addr.saturating_add(row.size);
    while a < end {
        match img.exec_u16(a) {
            Some(w) => words.push(w),
            None => break,
        }
        a += 2;
    }
    let mut out = Vec::new();
    let mut k = 0;
    while k < words.len() {
        let addr = row.addr + 2 * k as u64;
        match decode(table, &words[k..]) {
            Decoded::Row { instr, words: n } => {
                let n = usize::from(n);
                match classify(addr, &instr) {
                    Some((flow, sp)) if n >= 1 && k + n <= words.len() => {
                        out.push(Slot::Ok(Ins {
                            addr,
                            flow,
                            sp,
                            eff: eff_of(&instr),
                        }));
                        k += n;
                    }
                    _ => {
                        out.push(Slot::Bad(addr));
                        k += n.max(1);
                    }
                }
            }
            Decoded::Undefined => {
                out.push(Slot::Bad(addr));
                k += 1;
            }
        }
    }
    if a < end {
        // A word outside every executable segment: nothing to decode there.
        out.push(Slot::Bad(a));
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Lookups over the annotation.

struct Rows<'a> {
    ann: &'a Annotation,
    fn_by_name: BTreeMap<&'a Symbol, &'a AnnFn>,
}

impl<'a> Rows<'a> {
    fn new(ann: &'a Annotation) -> Self {
        let fn_by_name = ann.functions.iter().map(|f| (&f.symbol, f)).collect();
        Rows { ann, fn_by_name }
    }

    fn block_start(&self, func: &Symbol, addr: u64) -> bool {
        self.ann
            .blocks
            .iter()
            .any(|r| r.kind == AnnRowKind::Block && &r.func == func && r.addr == addr)
    }

    fn in_pool_or_pad(&self, addr: u64) -> bool {
        self.ann.blocks.iter().any(|r| {
            matches!(r.kind, AnnRowKind::Pool | AnnRowKind::Pad)
                && addr >= r.addr
                && addr - r.addr < r.size
        })
    }

    fn in_pool_of(&self, func: &Symbol, at: u64) -> bool {
        self.ann.blocks.iter().any(|r| {
            r.kind == AnnRowKind::Pool
                && &r.func == func
                && at >= r.addr
                && at.checked_add(4).is_some_and(|e| e <= r.addr + r.size)
        })
    }

    /// A `bl` target is the address of a function its `calls` row names.
    fn call_ok(&self, at: u64, target: u64) -> bool {
        self.ann.calls.iter().filter(|c| c.addr == at).any(|c| {
            c.targets
                .iter()
                .any(|t| self.fn_by_name.get(t).is_some_and(|f| f.addr == target))
        })
    }

    fn has_calls_row(&self, at: u64) -> bool {
        self.ann.calls.iter().any(|c| c.addr == at)
    }
}

/// The successors of a row, read from its decoded last instruction.
fn successors(row: &AnnBlock, ins: &[Ins]) -> Vec<u64> {
    let next = row.addr + row.size;
    match ins.last().map(|i| i.flow) {
        Some(Flow::Branch {
            target,
            cond: false,
        }) => vec![target],
        Some(Flow::Branch { target, cond: true }) => vec![target, next],
        Some(Flow::Ret | Flow::Trap { .. } | Flow::Indirect) | None => vec![],
        Some(Flow::Plain | Flow::Call { .. } | Flow::PoolLoad { .. }) => vec![next],
    }
}

/// The AN3 defect of one instruction, if any.
fn an3_of(rows: &Rows<'_>, row: &AnnBlock, i: &Ins, is_last: bool) -> Option<An3> {
    let func = &row.func;
    let why = match i.flow {
        Flow::Branch { target, .. } => {
            if rows.in_pool_or_pad(target) {
                Some(An3::BranchIntoPoolOrPad)
            } else if !rows.block_start(func, target) {
                Some(An3::TargetNotAStart)
            } else if !is_last {
                Some(An3::BranchLeavesRow)
            } else {
                None
            }
        }
        Flow::Call {
            target: Some(target),
        } => {
            if rows.in_pool_or_pad(target) {
                Some(An3::BranchIntoPoolOrPad)
            } else if !rows.call_ok(i.addr, target) {
                Some(An3::TargetNotAStart)
            } else {
                None
            }
        }
        Flow::Call { target: None } => (!rows.has_calls_row(i.addr)).then_some(An3::IndirectBranch),
        Flow::Indirect => Some(An3::IndirectBranch),
        Flow::Ret | Flow::Trap { .. } => (!is_last).then_some(An3::BranchLeavesRow),
        Flow::PoolLoad { at } => (!rows.in_pool_of(func, at)).then_some(An3::PoolLoadOutsidePool),
        Flow::Plain => None,
    };
    if why.is_some() || !is_last {
        return why;
    }
    // The last instruction against the row's `end`.
    let next_is_block = rows.block_start(func, row.addr + row.size);
    let ok = match (row.end, i.flow) {
        (Some(BlockEnd::Fall), Flow::Plain | Flow::Call { .. } | Flow::PoolLoad { .. })
        | (Some(BlockEnd::Branch), Flow::Branch { cond: true, .. }) => next_is_block,
        (Some(BlockEnd::Branch), Flow::Branch { cond: false, .. })
        | (Some(BlockEnd::Ret), Flow::Ret) => true,
        (Some(BlockEnd::Trap), Flow::Trap { imm }) => imm == 0,
        _ => false,
    };
    (!ok).then_some(An3::EndMismatch)
}

// ---------------------------------------------------------------------------------------------
// AN2.

/// Maximal runs of executable bytes in no row and no foreign extent: their first bytes and ends.
fn unprovenanced(img: &Image<'_>, rows: &Rows<'_>) -> Vec<(u64, u64)> {
    let ann = rows.ann;
    let mut cov: Vec<(u64, u64)> = ann
        .blocks
        .iter()
        .filter(|r| rows.fn_by_name.contains_key(&r.func))
        .map(|r| (r.addr, r.addr.saturating_add(r.size)))
        .chain(
            ann.functions
                .iter()
                .filter(|f| matches!(f.provenance, Provenance::Foreign { .. }))
                .map(|f| (f.addr, f.addr.saturating_add(f.size))),
        )
        .filter(|(lo, hi)| lo < hi)
        .collect();
    cov.sort_unstable();
    let mut segs: Vec<Seg> = img.segs.iter().filter(|s| s.exec).copied().collect();
    segs.sort_by_key(|s| s.va);
    let mut runs = Vec::new();
    for s in segs {
        let end = s.va + s.len;
        let mut cur = s.va;
        for &(lo, hi) in &cov {
            if hi <= cur {
                continue;
            }
            if lo >= end {
                break;
            }
            if lo > cur {
                runs.push((cur, lo));
            }
            cur = cur.max(hi);
            if cur >= end {
                break;
            }
        }
        if cur < end {
            runs.push((cur, end));
        }
    }
    runs
}

// ---------------------------------------------------------------------------------------------
// AN4 and AN6 over one function's graph.

/// The deepest stack-pointer excursion over every path from entry; `u32::MAX` where depths at a
/// join disagree or the depth cannot be read.
fn frame_read(entry: u64, graph: &BTreeMap<u64, (Vec<Ins>, Vec<u64>)>) -> u32 {
    let mut at: BTreeMap<u64, i64> = BTreeMap::new();
    at.insert(entry, 0);
    let mut todo = vec![entry];
    let mut deepest = 0i64;
    while let Some(n) = todo.pop() {
        let Some((ins, succ)) = graph.get(&n) else {
            return u32::MAX;
        };
        let mut d = at[&n];
        for i in ins {
            match i.sp {
                Sp::Unknown => return u32::MAX,
                Sp::Delta(x) => d += x,
            }
            if d < 0 {
                return u32::MAX;
            }
            deepest = deepest.max(d);
        }
        for &s in succ {
            match at.get(&s) {
                Some(&e) if e != d => return u32::MAX,
                Some(_) => {}
                None => {
                    at.insert(s, d);
                    todo.push(s);
                }
            }
        }
    }
    u32::try_from(deepest).unwrap_or(u32::MAX)
}

/// Loop headers found from the graph alone, and whether it is irreducible.
fn loops(entry: u64, graph: &BTreeMap<u64, (Vec<Ins>, Vec<u64>)>) -> (BTreeSet<u64>, bool) {
    // Reachable nodes.
    let mut reach = BTreeSet::new();
    let mut todo = vec![entry];
    while let Some(n) = todo.pop() {
        if graph.contains_key(&n) && reach.insert(n) {
            todo.extend(graph[&n].1.iter().copied());
        }
    }
    let mut preds: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for &n in &reach {
        for &s in &graph[&n].1 {
            if reach.contains(&s) {
                preds.entry(s).or_default().push(n);
            }
        }
    }
    // Dominators, iterated to the fixed point.
    let mut dom: BTreeMap<u64, BTreeSet<u64>> = reach
        .iter()
        .map(|&n| {
            let set = if n == entry {
                BTreeSet::from([n])
            } else {
                reach.clone()
            };
            (n, set)
        })
        .collect();
    let mut changed = true;
    while changed {
        changed = false;
        for &n in &reach {
            if n == entry {
                continue;
            }
            let mut new: Option<BTreeSet<u64>> = None;
            for p in preds.get(&n).into_iter().flatten() {
                new = Some(match new {
                    None => dom[p].clone(),
                    Some(s) => s.intersection(&dom[p]).copied().collect(),
                });
            }
            let mut new = new.unwrap_or_default();
            new.insert(n);
            if new != dom[&n] {
                dom.insert(n, new);
                changed = true;
            }
        }
    }
    // Back edges: u -> h with h dominating u. The rest must be acyclic.
    let mut headers = BTreeSet::new();
    let mut fwd: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for &u in &reach {
        for &h in &graph[&u].1 {
            if !reach.contains(&h) {
                continue;
            }
            if dom[&u].contains(&h) {
                headers.insert(h);
            } else {
                fwd.entry(u).or_default().push(h);
            }
        }
    }
    (headers, has_cycle(&reach, &fwd))
}

fn has_cycle(nodes: &BTreeSet<u64>, g: &BTreeMap<u64, Vec<u64>>) -> bool {
    // Kahn: a cycle leaves nodes with in-degree > 0.
    let mut indeg: BTreeMap<u64, usize> = nodes.iter().map(|&n| (n, 0)).collect();
    for ss in g.values() {
        for s in ss {
            *indeg.entry(*s).or_default() += 1;
        }
    }
    let mut ready: Vec<u64> = indeg
        .iter()
        .filter(|&(_, &d)| d == 0)
        .map(|(&n, _)| n)
        .collect();
    let mut seen = 0;
    while let Some(n) = ready.pop() {
        seen += 1;
        for s in g.get(&n).into_iter().flatten() {
            let d = indeg.get_mut(s).expect("node");
            *d -= 1;
            if *d == 0 {
                ready.push(*s);
            }
        }
    }
    seen != indeg.len()
}

// ---------------------------------------------------------------------------------------------
// AN5.

/// `indirect`: the addresses of the decoded indirect calls (`blx_r`); a `calls` row there is trusted
/// whatever its size, since the image names no target (decision N14-Q240).
fn trusted_rows(ann: &Annotation, indirect: &BTreeSet<u64>) -> Vec<Symbol> {
    let mut fns: Vec<&AnnFn> = ann
        .functions
        .iter()
        .filter(|f| f.provenance == Provenance::FirstParty)
        .collect();
    fns.sort_by_key(|f| f.addr);
    let mut out: Vec<Symbol> = fns
        .iter()
        .map(|f| Symbol::new(format!("rows @{}", f.symbol)))
        .collect();
    let mut bounds: Vec<&AnnBlock> = ann.blocks.iter().filter(|r| r.bound.is_some()).collect();
    bounds.sort_by_key(|r| r.addr);
    out.extend(
        bounds
            .iter()
            .map(|r| Symbol::new(format!("bound @{} {:#010x}", r.func, r.addr))),
    );
    let mut sets: Vec<u64> = ann
        .calls
        .iter()
        .filter(|c| c.targets.len() > 1 || indirect.contains(&c.addr))
        .map(|c| c.addr)
        .collect();
    sets.sort_unstable();
    sets.dedup();
    out.extend(sets.iter().map(|a| Symbol::new(format!("calls {a:#010x}"))));
    out
}

/// AN4 and AN6 of one first-party function whose rows all decoded clean.
fn graph_defects(
    ann: &Annotation,
    f: &AnnFn,
    decoded: &BTreeMap<(&Symbol, u64), Vec<Ins>>,
) -> (Option<VerifyDefect>, Vec<VerifyDefect>) {
    let graph: BTreeMap<u64, (Vec<Ins>, Vec<u64>)> = ann
        .blocks
        .iter()
        .filter(|r| r.kind == AnnRowKind::Block && r.func == f.symbol)
        .map(|r| {
            let ins = decoded.get(&(&r.func, r.addr)).cloned().unwrap_or_default();
            let succ = successors(r, &ins);
            (r.addr, (ins, succ))
        })
        .collect();
    let read = frame_read(f.addr, &graph);
    let an4 = (u64::from(read) != f.frame_bytes).then(|| VerifyDefect::AN4 {
        func: f.symbol.clone(),
        read,
        stated: u32::try_from(f.frame_bytes).unwrap_or(u32::MAX),
    });
    let (headers, irreducible) = loops(f.addr, &graph);
    let header_unbound = headers.iter().any(|h| {
        !ann.blocks.iter().any(|r| {
            r.kind == AnnRowKind::Block && r.func == f.symbol && r.addr == *h && r.bound.is_some()
        })
    });
    let stray_bound = ann.blocks.iter().any(|r| {
        r.func == f.symbol
            && r.bound.is_some()
            && !(r.kind == AnnRowKind::Block && headers.contains(&r.addr))
    });
    let an6 = [
        (header_unbound, An6::LoopWithoutBound),
        (irreducible, An6::Irreducible),
        (stray_bound, An6::BoundOnNonLoop),
    ]
    .into_iter()
    .filter(|(hit, _)| *hit)
    .map(|(_, why)| VerifyDefect::AN6 {
        func: f.symbol.clone(),
        why,
    })
    .collect();
    (an4, an6)
}

// ---------------------------------------------------------------------------------------------

/// Stage 9 (AN2 to AN7); AN8 to AN11 need the facts of [`verify_image_with`].
///
/// # Errors
/// Every [`VerifyDefect`] found, in the order of 29.5.3 (AN2, AN3 by address, AN4, AN6 by function
/// address); or the one AN7 defect.
pub fn verify_image(
    elf: &[u8],
    ann: &Annotation,
    table: &McTable,
) -> Result<VerifiedImage, Vec<VerifyDefect>> {
    verify_image_with(elf, ann, table, None)
}

// frob:accept COH003 because="verify_image_with is the stage 9 orchestrator and hashes the image first (AN7); the hash call stays here so the quartzite to regolith.hash edge keeps its key (SYS013)"
/// Stage 9 (AN2 to AN7, and AN8 to AN11 when `facts` are given, N14-L523).
///
/// # Errors
/// Every [`VerifyDefect`] found, in the order of 29.5.3 (AN2 by address, AN3 by address, AN4 by
/// function address, AN6 by function address then cause, AN8, AN9, AN10, AN11, each by address); or
/// the one AN7 defect.
pub fn verify_image_with(
    elf: &[u8],
    ann: &Annotation,
    table: &McTable,
    facts: Option<&ImageFacts>,
) -> Result<VerifiedImage, Vec<VerifyDefect>> {
    // AN7 first; nothing else runs after it fails.
    if sha256(elf) != ann.image {
        return Err(vec![VerifyDefect::AN7 {
            why: An7::HashMismatch,
        }]);
    }
    let Some(img) = parse_elf(elf, table) else {
        return Err(vec![VerifyDefect::AN7 { why: An7::NotElf }]);
    };
    let rows = Rows::new(ann);
    let mut bad_fns: BTreeSet<&Symbol> = BTreeSet::new();

    // AN2.
    let runs = unprovenanced(&img, &rows);
    mark_an2_fns(ann, &runs, &mut bad_fns);

    // AN3: decode every `block` and `veneer` row.
    let (an3, decoded) = decode_blocks(&img, table, ann, &rows, &mut bad_fns);

    // AN4 and AN6, for a first-party function with no AN2 or AN3 defect.
    let (an4, an6, shape_bad) = frame_and_shape(ann, &bad_fns, &decoded);

    let mut out: Vec<VerifyDefect> = runs
        .iter()
        .map(|&(addr, _)| VerifyDefect::AN2 { addr })
        .collect();
    out.extend(
        an3.into_iter()
            .map(|(addr, why)| VerifyDefect::AN3 { addr, why }),
    );
    out.extend(an4);
    out.extend(an6);
    let mut checks = 0;
    if let Some(facts) = facts {
        let cx = layout::Cx {
            img: &img,
            ann,
            rows: &rows,
            decoded: &decoded,
            bad_fns: &bad_fns,
            shape_bad: &shape_bad,
            facts,
        };
        let (found, n) = layout::check(&cx);
        out.extend(found);
        checks = n;
    }
    if out.is_empty() {
        Ok(VerifiedImage {
            trusted_rows: trusted_rows(ann, &indirect_calls(&decoded)),
            checks,
        })
    } else {
        Err(out)
    }
}

/// Functions overlapping an unprovenanced run (AN2) are bad.
fn mark_an2_fns<'a>(ann: &'a Annotation, runs: &[(u64, u64)], bad_fns: &mut BTreeSet<&'a Symbol>) {
    for &(lo, hi) in runs {
        for f in &ann.functions {
            if f.addr < hi && lo < f.addr.saturating_add(f.size) {
                bad_fns.insert(&f.symbol);
            }
        }
    }
}

/// Decoded instructions per `(function, block address)`.
type BlockIns<'a> = BTreeMap<(&'a Symbol, u64), Vec<Ins>>;

/// AN3 over every `block` and `veneer` row; the decoded blocks come back for the later rules.
fn decode_blocks<'a>(
    img: &Image<'_>,
    table: &McTable,
    ann: &'a Annotation,
    rows: &Rows<'_>,
    bad_fns: &mut BTreeSet<&'a Symbol>,
) -> (BTreeMap<u64, An3>, BlockIns<'a>) {
    let mut an3: BTreeMap<u64, An3> = BTreeMap::new();
    let mut decoded: BlockIns<'a> = BTreeMap::new();
    for row in &ann.blocks {
        match row.kind {
            AnnRowKind::Pool | AnnRowKind::Pad => continue,
            // No veneer shape exists in slice 1 (LK5 waits for stage S3): nothing to verify it by.
            AnnRowKind::Veneer => {
                an3.entry(row.addr).or_insert(An3::Undecodable);
                bad_fns.insert(&row.func);
                continue;
            }
            AnnRowKind::Block => {}
        }
        let slots = decode_row(img, table, row);
        let n = slots.len();
        let mut ins = Vec::new();
        for (j, s) in slots.iter().enumerate() {
            let why = match s {
                Slot::Bad(_) => Some(An3::Undecodable),
                Slot::Ok(i) => {
                    ins.push(*i);
                    an3_of(rows, row, i, j + 1 == n)
                }
            };
            if let Some(why) = why {
                an3.entry(slot_addr(s)).or_insert(why);
                bad_fns.insert(&row.func);
            }
        }
        decoded.insert((&row.func, row.addr), ins);
    }
    // A first-party function is entered at a block start of its own.
    for f in &ann.functions {
        if f.provenance == Provenance::FirstParty && !rows.block_start(&f.symbol, f.addr) {
            an3.entry(f.addr).or_insert(An3::TargetNotAStart);
            bad_fns.insert(&f.symbol);
        }
    }
    (an3, decoded)
}

/// AN4 (frame) and AN6 (shape) defects, plus the functions with an AN6 defect.
fn frame_and_shape<'a>(
    ann: &'a Annotation,
    bad_fns: &BTreeSet<&Symbol>,
    decoded: &BlockIns<'_>,
) -> (Vec<VerifyDefect>, Vec<VerifyDefect>, BTreeSet<&'a Symbol>) {
    let mut fns: Vec<&AnnFn> = ann
        .functions
        .iter()
        .filter(|f| f.provenance == Provenance::FirstParty && !bad_fns.contains(&f.symbol))
        .collect();
    fns.sort_by_key(|f| f.addr);
    let mut an4 = Vec::new();
    let mut an6 = Vec::new();
    let mut shape_bad: BTreeSet<&Symbol> = BTreeSet::new();
    for f in fns {
        let (frame, shape) = graph_defects(ann, f, decoded);
        an4.extend(frame);
        if !shape.is_empty() {
            shape_bad.insert(&f.symbol);
        }
        an6.extend(shape);
    }
    (an4, an6, shape_bad)
}

/// Addresses of calls whose target is not known.
fn indirect_calls(decoded: &BlockIns<'_>) -> BTreeSet<u64> {
    decoded
        .values()
        .flatten()
        .filter(|i| i.flow == (Flow::Call { target: None }))
        .map(|i| i.addr)
        .collect()
}
