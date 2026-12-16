//! `quartzite-emu`: the LI5 emulator, dev-only and never shipped (quartzite 29.5.1; decision N14-Q234).
//!
//! Executes the instructions the `mc` decoder returns over the image's bytes, with scripted loads and
//! stores outside the image's RAM and flash extents, and returns the interpreter's trace type. A row it
//! has no semantics for fails as `unsupported`, never as a pass. A dev-dependency of tests only.
//!
//! What it reads and prints (29.5.1 LI5, 29.5.7 Image form, decision N14-Q239):
//! - memory is the bytes of every `PT_LOAD` segment, placed at its physical address (the load image of
//!   a `data` extent sits at its load address), plus the RAM extents of the address map (`data`,
//!   `bss`, `noinit`, the stack); an unwritten RAM byte reads as zero (the emulator does not judge
//!   `ram_init`, the interpreter does);
//! - an access wholly inside that memory is no event; every other access is scripted and is one
//!   `access` line: a load prints as `volatile`, a store as `mmio1` (the image cannot tell the class,
//!   so a case whose trace has a `volatile` store or an `mmio1` load outside memory is
//!   interpreter-only), in the space [`SPACE`];
//! - `wfi` is `intrinsic wait` and counts as a `wait` of LI8 (the world's [`InterpWorld::wait`]
//!   ends the run `end idle`); `udf` ends `trap #<r0>`; an exhausted scripted load ends
//!   `script_end`; `mrs` and `msr` of `BASEPRI` and `BASEPRI_MAX` (N14-L468) are the `mask_raise`
//!   and `mask_restore` of LI8, the raise writing only where it masks more; `cpsid_i` and `cpsie_i`
//!   (the `masking: global` shape, not built) are `unsupported`.
//!
//! Entry runs (LI9; decisions N14-Q242, N14-Q243): an [`Emu`] keeps the image's memory from one run
//! to the next. [`Emu::run_reset`] starts as the architecture resets; [`Emu::run_entry`] starts at a
//! function's `fn_addr` value on the RAM earlier runs left, with the stack pointer at the top of the
//! `stack` extent and the link register holding [`ENTRY_RETURN`], and ends `end ret` when control is
//! transferred to that value. No register, flag or stacked word is carried between runs. This is no
//! model of exception entry: nothing is stacked, no priority is compared, no pending bit is read.

use std::collections::BTreeMap;

use quartzite_lir::{
    AccessClass, AddressMap, InterpError, InterpWorld, LirTrace, Symbol, TraceEnd, TraceEvent,
};
use quartzite_mc::{Decoded, McInstr, McTable, decode};

/// The space every access line names: the one address space of a Thumb part in this edition. The
/// address map carries no space names, so the region table's space of an Arm build is assumed.
pub const SPACE: &str = "mem";

/// The address width of every access line: the image is ELF32 (29.5.7 Image form), one 32-bit space.
pub const ADDR_BITS: u8 = 32;

/// Instructions executed before the run ends `step_limit` (no corpus case reaches it).
pub const STEP_LIMIT: u64 = 1_000_000;

/// The Thumb architecture profile's `entry_return` value (29.5.1 LI5, decision N14-Q243): the link
/// register of an entry run, a value no function address has. UNVERIFIED against the Arm manual.
pub const ENTRY_RETURN: u32 = 0xffff_fff9;

const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;

fn rd16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn rd32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn malformed(s: &str) -> InterpError {
    InterpError::MalformedCase(format!("emu: {s}"))
}

/// One `PT_LOAD` segment.
struct Segment {
    addr: u64,
    memsz: u64,
    exec: bool,
}

/// A linked image on the emulator: its memory, kept between runs (LI9).
#[derive(Debug, Clone)]
pub struct Emu {
    mem: BTreeMap<u64, u8>,
    /// Address ranges (lo, hi) that are memory, not scripted.
    owned: Vec<(u64, u64)>,
    exec: Vec<(u64, u64)>,
    /// The address of the `vectors` segment (the first program header, 29.5.7 Image form).
    vec_at: u64,
    /// The top of the `stack` extent.
    stack_hi: u64,
    space: Symbol,
}

/// The emulated machine of one run.
#[allow(clippy::struct_excessive_bools)] // the four condition flags
struct Machine<'w> {
    r: [u32; 16],
    n: bool,
    z: bool,
    c: bool,
    v: bool,
    /// `BASEPRI`; zero masks nothing.
    basepri: u32,
    emu: &'w mut Emu,
    events: Vec<TraceEvent>,
    world: &'w mut dyn InterpWorld,
    space: Symbol,
}

/// How a step ends the run, when it does.
enum Stop {
    End(TraceEnd),
    Err(InterpError),
}

impl From<InterpError> for Stop {
    fn from(e: InterpError) -> Self {
        Stop::Err(e)
    }
}

fn parse_elf(elf: &[u8]) -> Result<(Vec<Segment>, BTreeMap<u64, u8>), InterpError> {
    if elf.get(0..4) != Some(b"\x7fELF".as_slice())
        || elf.get(4) != Some(&1)
        || elf.get(5) != Some(&1)
    {
        return Err(malformed("not an ELF32 little-endian image"));
    }
    let phoff = rd32(elf, 0x1c).ok_or_else(|| malformed("short header"))? as usize;
    let phentsize = usize::from(rd16(elf, 0x2a).ok_or_else(|| malformed("short header"))?);
    let phnum = usize::from(rd16(elf, 0x2c).ok_or_else(|| malformed("short header"))?);
    let mut segs = Vec::new();
    let mut mem = BTreeMap::new();
    for k in 0..phnum {
        let h = phoff + k * phentsize;
        let field = |o: usize| rd32(elf, h + o).ok_or_else(|| malformed("short program header"));
        if field(0)? != PT_LOAD {
            continue;
        }
        let offset = field(4)? as usize;
        let paddr = u64::from(field(12)?);
        let filesz = field(16)? as usize;
        let memsz = u64::from(field(20)?);
        let flags = field(24)?;
        let bytes = elf
            .get(offset..offset + filesz)
            .ok_or_else(|| malformed("segment outside the file"))?;
        for (i, &b) in bytes.iter().enumerate() {
            mem.insert(paddr + i as u64, b);
        }
        segs.push(Segment {
            addr: paddr,
            memsz,
            exec: flags & PF_X != 0,
        });
    }
    if segs.is_empty() {
        return Err(malformed("no PT_LOAD segment"));
    }
    Ok((segs, mem))
}

fn op(i: &McInstr, name: &str) -> Result<u32, InterpError> {
    let v = i
        .operands
        .get(&Symbol::new(name))
        .ok_or_else(|| malformed("operand missing"))?;
    // Branch fields are signed; two's complement in 32 bits is what address arithmetic wants.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Ok(*v as u32)
}

impl Machine<'_> {
    fn is_owned(&self, addr: u64, bytes: u64) -> bool {
        self.emu
            .owned
            .iter()
            .any(|&(lo, hi)| lo <= addr && addr + bytes <= hi)
    }

    fn read_mem(&self, addr: u64, bytes: u64) -> u32 {
        (0..bytes).fold(0_u32, |acc, i| {
            acc | (u32::from(self.emu.mem.get(&(addr + i)).copied().unwrap_or(0)) << (8 * i))
        })
    }

    fn load(&mut self, addr: u32, bytes: u8) -> Result<u32, Stop> {
        let a = u64::from(addr);
        if self.is_owned(a, u64::from(bytes)) {
            return Ok(self.read_mem(a, u64::from(bytes)));
        }
        let width = bytes * 8;
        let Some(v) = self.world.load(&self.space, a, width) else {
            return Err(Stop::End(TraceEnd::ScriptEnd));
        };
        let mask = if width >= 32 {
            u64::from(u32::MAX)
        } else {
            (1_u64 << width) - 1
        };
        let v = v & mask;
        self.events.push(TraceEvent::Access {
            class: AccessClass::Volatile,
            store: false,
            space: self.space.clone(),
            addr_bits: ADDR_BITS,
            addr: a,
            width,
            value: v,
        });
        #[allow(clippy::cast_possible_truncation)]
        Ok(v as u32)
    }

    fn store(&mut self, addr: u32, bytes: u8, value: u32) {
        let a = u64::from(addr);
        if self.is_owned(a, u64::from(bytes)) {
            for i in 0..bytes {
                self.emu
                    .mem
                    .insert(a + u64::from(i), value.to_le_bytes()[usize::from(i)]);
            }
            return;
        }
        let width = bytes * 8;
        let v = if width >= 32 {
            u64::from(value)
        } else {
            u64::from(value) & ((1_u64 << width) - 1)
        };
        self.world.store(&self.space, a, width, v);
        self.events.push(TraceEvent::Access {
            class: AccessClass::Mmio1,
            store: true,
            space: self.space.clone(),
            addr_bits: ADDR_BITS,
            addr: a,
            width,
            value: v,
        });
    }

    fn nz(&mut self, x: u32) {
        self.n = x >> 31 == 1;
        self.z = x == 0;
    }

    /// `a + b + carry` with NZCV (the manual's `AddWithCarry`).
    fn add_flags(&mut self, a: u32, b: u32, carry: bool) -> u32 {
        let wide = u64::from(a) + u64::from(b) + u64::from(carry);
        #[allow(clippy::cast_possible_truncation)]
        let r = wide as u32;
        self.nz(r);
        self.c = wide > u64::from(u32::MAX);
        self.v = ((a ^ r) & (b ^ r)) >> 31 == 1;
        r
    }

    fn sub_flags(&mut self, a: u32, b: u32) -> u32 {
        self.add_flags(a, !b, true)
    }

    fn cond(&self, c: u32) -> bool {
        match c {
            0 => self.z,
            1 => !self.z,
            2 => self.c,
            3 => !self.c,
            4 => self.n,
            5 => !self.n,
            6 => self.v,
            7 => !self.v,
            8 => self.c && !self.z,
            9 => !self.c || self.z,
            10 => self.n == self.v,
            11 => self.n != self.v,
            12 => !self.z && self.n == self.v,
            _ => self.z || self.n != self.v,
        }
    }
}

/// One instruction; `Ok(())` continues the run.
#[allow(clippy::too_many_lines, clippy::many_single_char_names)] // m machine, i instr, a addr, n words, ..
fn step(m: &mut Machine<'_>, table: &McTable) -> Result<(), Stop> {
    let pc = m.r[15];
    let a = u64::from(pc);
    if !m.emu.exec.iter().any(|&(lo, hi)| lo <= a && a + 2 <= hi) {
        return Err(malformed("pc outside every executable segment").into());
    }
    #[allow(clippy::cast_possible_truncation)]
    let words = [m.read_mem(a, 2) as u16, m.read_mem(a + 2, 2) as u16];
    let (i, n) = match decode(table, &words) {
        Decoded::Row { instr, words } => (instr, words),
        Decoded::Undefined => return Err(InterpError::Unsupported("undecodable word").into()),
    };
    let next = pc.wrapping_add(2 * u32::from(n));
    let pc_read = pc.wrapping_add(4);
    let reg = |m: &Machine<'_>, k: u32| -> u32 { if k == 15 { pc_read } else { m.r[k as usize] } };
    let mut new_pc = next;
    match i.row.as_str() {
        "nop" => {}
        "mov_r" => {
            let v = reg(m, op(&i, "rm")?);
            let d = op(&i, "rd")?;
            if d == 15 {
                new_pc = v & !1;
            } else {
                m.r[d as usize] = v;
            }
        }
        "movs_i8" => {
            let v = op(&i, "imm8")?;
            m.r[op(&i, "rd")? as usize] = v;
            m.nz(v);
        }
        "adds_i8" | "subs_i8" => {
            let d = op(&i, "rdn")? as usize;
            let imm = op(&i, "imm8")?;
            m.r[d] = if i.row.as_str() == "adds_i8" {
                m.add_flags(m.r[d], imm, false)
            } else {
                m.sub_flags(m.r[d], imm)
            };
        }
        "adds_r" | "subs_r" => {
            let x = m.r[op(&i, "rn")? as usize];
            let y = m.r[op(&i, "rm")? as usize];
            let r = if i.row.as_str() == "adds_r" {
                m.add_flags(x, y, false)
            } else {
                m.sub_flags(x, y)
            };
            m.r[op(&i, "rd")? as usize] = r;
        }
        "adcs" | "sbcs" => {
            // `AddWithCarry(x, y, c)` and `AddWithCarry(x, NOT(y), c)` with the carry flag in.
            let d = op(&i, "rdn")? as usize;
            let y = m.r[op(&i, "rm")? as usize];
            let y = if i.row.as_str() == "adcs" { y } else { !y };
            m.r[d] = m.add_flags(m.r[d], y, m.c);
        }
        "smull" | "smlal" => {
            // Signed 32 x 32 to 64; `smlal` adds the 64-bit value of RdHi:RdLo. No flags.
            let (lo, hi) = (op(&i, "rdlo")? as usize, op(&i, "rdhi")? as usize);
            let x = i64::from(m.r[op(&i, "rn")? as usize].cast_signed());
            let y = i64::from(m.r[op(&i, "rm")? as usize].cast_signed());
            let acc = if i.row.as_str() == "smlal" {
                (u64::from(m.r[hi]) << 32 | u64::from(m.r[lo])).cast_signed()
            } else {
                0
            };
            let r = x.wrapping_mul(y).wrapping_add(acc).cast_unsigned();
            m.r[lo] = u32::try_from(r & 0xFFFF_FFFF).unwrap_or(0);
            m.r[hi] = u32::try_from(r >> 32).unwrap_or(0);
        }
        "cmp_i8" => {
            let x = m.r[op(&i, "rn")? as usize];
            m.sub_flags(x, op(&i, "imm8")?);
        }
        "cmp_r" => {
            let x = m.r[op(&i, "rn")? as usize];
            let y = m.r[op(&i, "rm")? as usize];
            m.sub_flags(x, y);
        }
        "muls" => {
            let d = op(&i, "rdn")? as usize;
            let r = m.r[d].wrapping_mul(m.r[op(&i, "rm")? as usize]);
            m.r[d] = r;
            m.nz(r);
        }
        "sdiv" | "udiv" => {
            // The core's own semantics with no divide-by-zero trap enabled: a zero divisor gives 0,
            // the most negative value over -1 gives itself. The backend guards both (D9).
            let x = m.r[op(&i, "rn")? as usize];
            let y = m.r[op(&i, "rm")? as usize];
            #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
            let r = if y == 0 {
                0
            } else if i.row.as_str() == "udiv" {
                x / y
            } else {
                (x as i32).wrapping_div(y as i32) as u32
            };
            m.r[op(&i, "rd")? as usize] = r;
        }
        "ands" | "orrs" | "eors" => {
            let d = op(&i, "rdn")? as usize;
            let y = m.r[op(&i, "rm")? as usize];
            let r = match i.row.as_str() {
                "ands" => m.r[d] & y,
                "orrs" => m.r[d] | y,
                _ => m.r[d] ^ y,
            };
            m.r[d] = r;
            m.nz(r);
        }
        "mvns" => {
            let r = !m.r[op(&i, "rm")? as usize];
            m.r[op(&i, "rd")? as usize] = r;
            m.nz(r);
        }
        "lsls_i5" | "lsrs_i5" | "asrs_i5" => {
            let x = m.r[op(&i, "rm")? as usize];
            let imm = op(&i, "imm5")?;
            let r = match i.row.as_str() {
                "lsls_i5" => {
                    if imm > 0 {
                        m.c = (x >> (32 - imm)) & 1 == 1;
                    }
                    x.checked_shl(imm).unwrap_or(0)
                }
                "lsrs_i5" => {
                    let s = if imm == 0 { 32 } else { imm };
                    m.c = (u64::from(x) >> (s - 1)) & 1 == 1;
                    x.checked_shr(s).unwrap_or(0)
                }
                _ => {
                    let s = if imm == 0 { 32 } else { imm };
                    #[allow(clippy::cast_possible_wrap)]
                    let sx = i64::from(x as i32);
                    m.c = (sx >> (s - 1)) & 1 == 1;
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let r = (sx >> s) as u32;
                    r
                }
            };
            m.r[op(&i, "rd")? as usize] = r;
            m.nz(r);
        }
        "ldr_pc" => {
            let addr = (pc_read & !3).wrapping_add(op(&i, "imm8")? * 4);
            m.r[op(&i, "rt")? as usize] = m.load(addr, 4)?;
        }
        "ldr_i5" | "ldrb_i5" => {
            let b = i.row.as_str() == "ldr_i5";
            let scale = if b { 4 } else { 1 };
            let addr = m.r[op(&i, "rn")? as usize].wrapping_add(op(&i, "imm5")? * scale);
            m.r[op(&i, "rt")? as usize] = m.load(addr, if b { 4 } else { 1 })?;
        }
        "str_i5" | "strb_i5" => {
            let w = i.row.as_str() == "str_i5";
            let scale = if w { 4 } else { 1 };
            let addr = m.r[op(&i, "rn")? as usize].wrapping_add(op(&i, "imm5")? * scale);
            let v = m.r[op(&i, "rt")? as usize];
            m.store(addr, if w { 4 } else { 1 }, v);
        }
        "ldr_sp" => {
            let addr = m.r[13].wrapping_add(op(&i, "imm8")? * 4);
            m.r[op(&i, "rt")? as usize] = m.load(addr, 4)?;
        }
        "str_sp" => {
            let addr = m.r[13].wrapping_add(op(&i, "imm8")? * 4);
            let v = m.r[op(&i, "rt")? as usize];
            m.store(addr, 4, v);
        }
        "add_sp_i7" => m.r[13] = m.r[13].wrapping_add(op(&i, "imm7")? * 4),
        "sub_sp_i7" => m.r[13] = m.r[13].wrapping_sub(op(&i, "imm7")? * 4),
        "push" => {
            let regs = op(&i, "regs")?;
            let lr = op(&i, "lr")? == 1;
            let count = regs.count_ones() + u32::from(lr);
            let mut addr = m.r[13].wrapping_sub(4 * count);
            m.r[13] = addr;
            for k in 0..8 {
                if regs >> k & 1 == 1 {
                    let v = m.r[k];
                    m.store(addr, 4, v);
                    addr = addr.wrapping_add(4);
                }
            }
            if lr {
                let v = m.r[14];
                m.store(addr, 4, v);
            }
        }
        "pop" => {
            let regs = op(&i, "regs")?;
            let pcbit = op(&i, "pc")? == 1;
            let mut addr = m.r[13];
            for k in 0..8 {
                if regs >> k & 1 == 1 {
                    m.r[k] = m.load(addr, 4)?;
                    addr = addr.wrapping_add(4);
                }
            }
            if pcbit {
                new_pc = m.load(addr, 4)? & !1;
                addr = addr.wrapping_add(4);
            }
            m.r[13] = addr;
        }
        "b" => new_pc = pc_read.wrapping_add(op(&i, "imm11")?.wrapping_mul(2)),
        "b_cond" => {
            if m.cond(op(&i, "cond")?) {
                new_pc = pc_read.wrapping_add(op(&i, "imm8")?.wrapping_mul(2));
            }
        }
        "bl" => {
            m.r[14] = next | 1;
            new_pc = pc_read.wrapping_add(op(&i, "imm24")?.wrapping_mul(2));
        }
        "bx" => new_pc = reg(m, op(&i, "rm")?) & !1,
        "blx_r" => {
            let t = reg(m, op(&i, "rm")?);
            m.r[14] = next | 1;
            new_pc = t & !1;
        }
        "wfi" => {
            // LI8: a `wait` like the interpreter's; the world may end the run idle after it.
            m.events.push(TraceEvent::Wait);
            if !m.world.wait() {
                return Err(Stop::End(TraceEnd::Idle));
            }
        }
        "udf" => return Err(Stop::End(TraceEnd::Trap(m.r[0]))),
        "mrs" => {
            let d = op(&i, "rd")? as usize;
            match op(&i, "sysm")? {
                17 => m.r[d] = m.basepri,
                _ => return Err(InterpError::Unsupported("mrs of a register but BASEPRI").into()),
            }
        }
        "msr" => {
            let v = m.r[op(&i, "rn")? as usize];
            match op(&i, "sysm")? {
                17 => {
                    m.basepri = v;
                    m.events.push(TraceEvent::MaskRestore);
                }
                18 => {
                    // BASEPRI_MAX: a write of zero, or of a value that masks no more, changes nothing.
                    if v != 0 && (m.basepri == 0 || v < m.basepri) {
                        m.basepri = v;
                    }
                    m.events.push(TraceEvent::MaskRaise { level: v });
                }
                _ => return Err(InterpError::Unsupported("msr of a register but BASEPRI").into()),
            }
        }
        "cpsid_i" | "cpsie_i" => {
            return Err(InterpError::Unsupported("cpsid/cpsie: no mask_* shape yet").into());
        }
        _ => return Err(InterpError::Unsupported("instruction row").into()),
    }
    m.r[15] = new_pc;
    Ok(())
}

impl Emu {
    /// The image's memory: the bytes of every `PT_LOAD` segment and the RAM extents of `map`.
    ///
    /// # Errors
    /// [`InterpError::MalformedCase`] when the bytes are no ELF image of 29.5.7.
    pub fn new(elf: &[u8], map: &AddressMap) -> Result<Emu, InterpError> {
        let (segs, mem) = parse_elf(elf)?;
        let vec_at = segs[0].addr;
        let mut owned: Vec<(u64, u64)> = segs.iter().map(|s| (s.addr, s.addr + s.memsz)).collect();
        owned.extend(map.extents.values().map(|e| (e.lo, e.hi)));
        owned.push((map.stack.lo, map.stack.hi));
        let exec = segs
            .iter()
            .filter(|s| s.exec)
            .map(|s| (s.addr, s.addr + s.memsz))
            .collect();
        Ok(Emu {
            mem,
            owned,
            exec,
            vec_at,
            stack_hi: map.stack.hi,
            space: Symbol::new(SPACE),
        })
    }

    /// The same machine, naming `space` on every access line in place of [`SPACE`]. A build from
    /// source names its spaces after the part's fact file (16.1b), and the address map carries no
    /// space names, so the caller states the one the units' accesses name (ticket ~MSXBHS6).
    #[must_use]
    pub fn with_space(mut self, space: Symbol) -> Emu {
        self.space = space;
        self
    }

    /// The 32-bit word at index `k` of the `vectors` section (word 0 is the stack pointer word, word
    /// 1 the reset slot): a handler's `fn_addr` value, or 0 for an unbound slot.
    pub fn vector(&self, k: u64) -> u32 {
        let at = self.vec_at + 4 * k;
        (0..4).fold(0_u32, |acc, i| {
            acc | (u32::from(self.mem.get(&(at + i)).copied().unwrap_or(0)) << (8 * i))
        })
    }

    /// A run from reset (Thumb: SP and PC from the first two words of `vectors`).
    ///
    /// # Errors
    /// As [`run_image`].
    pub fn run_reset(
        &mut self,
        world: &mut dyn InterpWorld,
        table: &McTable,
    ) -> Result<LirTrace, InterpError> {
        let sp = self.vector(0) & !3;
        let pc = self.vector(1) & !1;
        self.run(sp, pc, u32::MAX, world, table)
    }

    /// An entry run of LI9: from `fn_addr` (bit 0 is the Thumb bit), on the memory earlier runs left,
    /// SP at the top of the `stack` extent, LR [`ENTRY_RETURN`]; `end ret` when control reaches it.
    ///
    /// # Errors
    /// As [`run_image`]; `MalformedCase` when `fn_addr` is zero (an unbound vector slot).
    pub fn run_entry(
        &mut self,
        fn_addr: u64,
        world: &mut dyn InterpWorld,
        table: &McTable,
    ) -> Result<LirTrace, InterpError> {
        let pc = u32::try_from(fn_addr).map_err(|_| malformed("fn_addr is not 32 bits wide"))?;
        if pc == 0 {
            return Err(malformed(
                "an entry run of a zero word (an unbound vector slot)",
            ));
        }
        let sp = u32::try_from(self.stack_hi).map_err(|_| malformed("stack is not 32 bits"))?;
        self.run(sp & !3, pc & !1, ENTRY_RETURN, world, table)
    }

    fn run(
        &mut self,
        sp: u32,
        pc: u32,
        lr: u32,
        world: &mut dyn InterpWorld,
        table: &McTable,
    ) -> Result<LirTrace, InterpError> {
        let space = self.space.clone();
        let mut m = Machine {
            r: [0; 16],
            n: false,
            z: false,
            c: false,
            v: false,
            basepri: 0,
            emu: self,
            events: Vec::new(),
            world,
            space,
        };
        m.r[13] = sp;
        m.r[15] = pc;
        m.r[14] = lr;
        let ret_to = ENTRY_RETURN & !1;
        let mut steps = 0_u64;
        let end = loop {
            if lr == ENTRY_RETURN && m.r[15] == ret_to {
                break TraceEnd::Ret(None);
            }
            if steps == STEP_LIMIT {
                break TraceEnd::StepLimit;
            }
            steps += 1;
            match step(&mut m, table) {
                Ok(()) => {}
                Err(Stop::End(e)) => break e,
                Err(Stop::Err(e)) => return Err(e),
            }
        };
        Ok(LirTrace {
            events: m.events,
            end,
        })
    }
}

/// Run a linked image from reset on a fresh [`Emu`] (Thumb: SP and PC from the first two words of
/// `vectors`).
///
/// # Errors
/// [`InterpError::Unsupported`] on an instruction row it has no semantics for;
/// [`InterpError::MalformedCase`] when the bytes are no ELF image of 29.5.7 or the run leaves code.
pub fn run_image(
    elf: &[u8],
    map: &AddressMap,
    world: &mut dyn InterpWorld,
    table: &McTable,
) -> Result<LirTrace, InterpError> {
    Emu::new(elf, map)?.run_reset(world, table)
}
