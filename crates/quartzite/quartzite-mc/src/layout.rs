//! Bit layouts of the Thumb rows (29.5.7 "Thumb rows of the first slice").
//!
//! Every pattern and field position below is the encoding the row's vector in
//! `conformance/quartzite/_toolchain/mc/thumb/vectors.tsv` cites (Arm `DDI0403C_errata_v3`, section and
//! encoding on each line); the vectors are the check against the manual until MC3 runs.

use crate::{McRow, OperandField, Symbol};

/// A field's place in the first word: `(shift, width)` parts, most significant part first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FieldLayout {
    parts: &'static [(u8, u8)],
    signed: bool,
}

impl FieldLayout {
    fn width(&self) -> u32 {
        self.parts.iter().map(|&(_, w)| u32::from(w)).sum()
    }
}

/// How a row's words are built from its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shape {
    /// One word: fixed bits plus fields.
    One {
        mask: u16,
        value: u16,
        fields: Vec<FieldLayout>,
    },
    /// Two words read as one 32-bit value, first word high: fixed bits plus fields (the field
    /// positions are bit positions of that value).
    Two {
        mask: u32,
        value: u32,
        fields: Vec<FieldLayout>,
    },
    /// `bl` T1 (A6.7.18): `11110 S imm10`, `11 J1 1 J2 imm11`, `I1 = NOT(J1 XOR S)`,
    /// `I2 = NOT(J2 XOR S)`; the one field is `S:I1:I2:imm10:imm11`, signed.
    Bl,
}

/// The private layout of one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Layout(Shape);

fn bits(v: u32, n: u32) -> u32 {
    v & ((1u32 << n) - 1)
}

fn sign_extend(raw: u32, width: u32) -> i64 {
    let v = i64::from(raw);
    if raw >> (width - 1) & 1 == 1 {
        v - (1i64 << width)
    } else {
        v
    }
}

/// The low `width` bits of `v`, two's complement (`v` already checked in range).
fn raw_of(v: i64, width: u32) -> u32 {
    let m = (1i64 << width) - 1;
    u32::try_from(v & m).expect("masked to at most 24 bits")
}

fn word(v: u32) -> u16 {
    u16::try_from(v).expect("a 16-bit word")
}

/// `value` with each field's bits placed.
fn pack(value: u32, fields: &[FieldLayout], vals: &[i64]) -> u32 {
    let mut w = value;
    for (f, &v) in fields.iter().zip(vals) {
        let raw = raw_of(v, f.width());
        let mut rem = f.width();
        for &(shift, width) in f.parts {
            let width = u32::from(width);
            rem -= width;
            w |= bits(raw >> rem, width) << shift;
        }
    }
    w
}

/// The field values of `w`, in field order.
fn unpack(w: u32, fields: &[FieldLayout]) -> Vec<i64> {
    fields
        .iter()
        .map(|f| {
            let mut raw = 0u32;
            for &(shift, width) in f.parts {
                let width = u32::from(width);
                raw = raw << width | bits(w >> shift, width);
            }
            if f.signed {
                sign_extend(raw, f.width())
            } else {
                i64::from(raw)
            }
        })
        .collect()
}

impl Layout {
    /// The words of the row for operand values in field order (each inside its range).
    pub(crate) fn encode(&self, vals: &[i64]) -> Vec<u16> {
        match &self.0 {
            Shape::One { value, fields, .. } => {
                vec![word(pack(u32::from(*value), fields, vals))]
            }
            Shape::Two { value, fields, .. } => {
                let w = pack(*value, fields, vals);
                vec![word(w >> 16), word(w & 0xffff)]
            }
            Shape::Bl => {
                let u = raw_of(vals[0], 24);
                let s = u >> 23 & 1;
                let i1 = u >> 22 & 1;
                let i2 = u >> 21 & 1;
                let j1 = 1 ^ i1 ^ s;
                let j2 = 1 ^ i2 ^ s;
                let w0 = 0xf000 | s << 10 | bits(u >> 11, 10);
                let w1 = 0xd000 | j1 << 13 | j2 << 11 | bits(u, 11);
                vec![word(w0), word(w1)]
            }
        }
    }

    /// The field values, in field order, when `words` starts with this row's pattern.
    pub(crate) fn decode(&self, words: &[u16]) -> Option<Vec<i64>> {
        match &self.0 {
            Shape::One {
                mask,
                value,
                fields,
            } => {
                let w = u32::from(*words.first()?);
                if w & u32::from(*mask) != u32::from(*value) {
                    return None;
                }
                Some(unpack(w, fields))
            }
            Shape::Two {
                mask,
                value,
                fields,
            } => {
                let [w0, w1, ..] = words else {
                    return None;
                };
                let w = u32::from(*w0) << 16 | u32::from(*w1);
                if w & *mask != *value {
                    return None;
                }
                Some(unpack(w, fields))
            }
            Shape::Bl => {
                let [w0, w1, ..] = words else {
                    return None;
                };
                let (w0, w1) = (u32::from(*w0), u32::from(*w1));
                if w0 & 0xf800 != 0xf000 || w1 & 0xd000 != 0xd000 {
                    return None;
                }
                let s = w0 >> 10 & 1;
                let i1 = 1 ^ (w1 >> 13 & 1) ^ s;
                let i2 = 1 ^ (w1 >> 11 & 1) ^ s;
                let raw = s << 23 | i1 << 22 | i2 << 21 | bits(w0, 10) << 11 | bits(w1, 11);
                Some(vec![sign_extend(raw, 24)])
            }
        }
    }
}

/// One field of a row in the source table: name, range, placement, signed.
type FieldDef = (&'static str, i64, i64, &'static [(u8, u8)], bool);

/// How a source row is laid out.
enum Pat {
    /// One word: `(mask, value)`.
    One(u16, u16),
    /// Two words as one value, first word high: `(mask, value)`.
    Two(u32, u32),
    /// `bl`, which scatters its field over two words.
    Bl,
}

/// One row of the source table: name, layout, fields.
type RowDef = (&'static str, Pat, Vec<FieldDef>);

const R3_0: &[(u8, u8)] = &[(0, 3)];
const R3_3: &[(u8, u8)] = &[(3, 3)];
const R3_8: &[(u8, u8)] = &[(8, 3)];
const I8_0: &[(u8, u8)] = &[(0, 8)];
const I5_6: &[(u8, u8)] = &[(6, 5)];

fn r3(name: &'static str, at: &'static [(u8, u8)]) -> FieldDef {
    (name, 0, 7, at, false)
}

/// Field places in the 32-bit value of a two-word row (first word high).
const W_RN: &[(u8, u8)] = &[(16, 4)];
const W_RD: &[(u8, u8)] = &[(8, 4)];
const W_RDLO: &[(u8, u8)] = &[(12, 4)];
const W_RM: &[(u8, u8)] = &[(0, 4)];

/// A register field of a two-word row; r13 to r15 are unpredictable there, so the range stops at r12.
fn reg4(name: &'static str, at: &'static [(u8, u8)]) -> FieldDef {
    (name, 0, 12, at, false)
}

fn imm8() -> FieldDef {
    ("imm8", 0, 255, I8_0, false)
}

fn imm5() -> FieldDef {
    ("imm5", 0, 31, I5_6, false)
}

// frob:accept DUP002 because="thumb_rows is the Thumb encoding table; each row differs in mnemonic and encoding, so the rows match in shape only; drop when frob ~ZQQAAW6 ships"
/// The rows of 29.5.7, in the order printed there.
#[allow(clippy::too_many_lines)]
pub(crate) fn thumb_rows() -> (Vec<McRow>, Vec<Layout>) {
    // (row, layout, fields).
    let defs: Vec<RowDef> = vec![
        // A6.7.76 MOV (register) T1: 01000110 D Rm Rd; rd = D:Rd.
        (
            "mov_r",
            Pat::One(0xff00, 0x4600),
            vec![
                ("rd", 0, 15, &[(7, 1), (0, 3)], false),
                ("rm", 0, 15, &[(3, 4)], false),
            ],
        ),
        // A6.7.75 MOV (immediate) T1: 00100 Rd imm8.
        (
            "movs_i8",
            Pat::One(0xf800, 0x2000),
            vec![r3("rd", R3_8), imm8()],
        ),
        // A6.7.3 ADD (immediate) T2: 00110 Rdn imm8.
        (
            "adds_i8",
            Pat::One(0xf800, 0x3000),
            vec![r3("rdn", R3_8), imm8()],
        ),
        // A6.7.132 SUB (immediate) T2: 00111 Rdn imm8.
        (
            "subs_i8",
            Pat::One(0xf800, 0x3800),
            vec![r3("rdn", R3_8), imm8()],
        ),
        // A6.7.4 ADD (register) T1: 0001100 Rm Rn Rd.
        (
            "adds_r",
            Pat::One(0xfe00, 0x1800),
            vec![r3("rd", R3_0), r3("rn", R3_3), r3("rm", &[(6, 3)])],
        ),
        // A6.7.133 SUB (register) T1: 0001101 Rm Rn Rd.
        (
            "subs_r",
            Pat::One(0xfe00, 0x1a00),
            vec![r3("rd", R3_0), r3("rn", R3_3), r3("rm", &[(6, 3)])],
        ),
        // MUL T1: 0100001101 Rn Rdm, `muls <Rdm>, <Rn>, <Rdm>`; the row names them `rm` and `rdn`.
        (
            "muls",
            Pat::One(0xffc0, 0x4340),
            vec![r3("rdn", R3_0), r3("rm", R3_3)],
        ),
        // SDIV T1: 111110111001 Rn, 1111 Rd 1111 Rm (two words).
        (
            "sdiv",
            Pat::Two(0xfff0_f0f0, 0xfb90_f0f0),
            vec![reg4("rd", W_RD), reg4("rn", W_RN), reg4("rm", W_RM)],
        ),
        // UDIV T1: 111110111011 Rn, 1111 Rd 1111 Rm (two words).
        (
            "udiv",
            Pat::Two(0xfff0_f0f0, 0xfbb0_f0f0),
            vec![reg4("rd", W_RD), reg4("rn", W_RN), reg4("rm", W_RM)],
        ),
        // ADC (register) T1: 0100000101 Rm Rdn (flag-carrying add, with `adds_r`).
        (
            "adcs",
            Pat::One(0xffc0, 0x4140),
            vec![r3("rdn", R3_0), r3("rm", R3_3)],
        ),
        // SBC (register) T1: 0100000110 Rm Rdn (flag-carrying subtract, with `subs_r`).
        (
            "sbcs",
            Pat::One(0xffc0, 0x4180),
            vec![r3("rdn", R3_0), r3("rm", R3_3)],
        ),
        // SMULL T1: 111110111000 Rn, RdLo RdHi 0000 Rm (two words).
        (
            "smull",
            Pat::Two(0xfff0_00f0, 0xfb80_0000),
            vec![
                reg4("rdlo", W_RDLO),
                reg4("rdhi", W_RD),
                reg4("rn", W_RN),
                reg4("rm", W_RM),
            ],
        ),
        // SMLAL T1: 111110111100 Rn, RdLo RdHi 0000 Rm (two words).
        (
            "smlal",
            Pat::Two(0xfff0_00f0, 0xfbc0_0000),
            vec![
                reg4("rdlo", W_RDLO),
                reg4("rdhi", W_RD),
                reg4("rn", W_RN),
                reg4("rm", W_RM),
            ],
        ),
        // MRS T1: 11110011111011111000 Rd SYSm (two words); `sysm` 16 is PRIMASK, 17 BASEPRI. Not
        // verified against the manual text (the vector says so).
        (
            "mrs",
            Pat::Two(0xffff_f000, 0xf3ef_8000),
            vec![reg4("rd", W_RD), ("sysm", 0, 255, &[(0, 8)], false)],
        ),
        // MSR (register) T1: 111100111000 Rn, 10001000 SYSm (two words); `sysm` 17 is BASEPRI and
        // 18 BASEPRI_MAX. Not verified against the manual text (the vector says so).
        (
            "msr",
            Pat::Two(0xfff0_ff00, 0xf380_8800),
            vec![("sysm", 0, 255, &[(0, 8)], false), reg4("rn", W_RN)],
        ),
        // A6.7.27 CMP (immediate) T1: 00101 Rn imm8.
        (
            "cmp_i8",
            Pat::One(0xf800, 0x2800),
            vec![r3("rn", R3_8), imm8()],
        ),
        // A6.7.28 CMP (register) T1: 0100001010 Rm Rn.
        (
            "cmp_r",
            Pat::One(0xffc0, 0x4280),
            vec![r3("rn", R3_0), r3("rm", R3_3)],
        ),
        // A6.7.9 AND (register) T1: 0100000000 Rm Rdn.
        (
            "ands",
            Pat::One(0xffc0, 0x4000),
            vec![r3("rdn", R3_0), r3("rm", R3_3)],
        ),
        // A6.7.91 ORR (register) T1: 0100001100 Rm Rdn.
        (
            "orrs",
            Pat::One(0xffc0, 0x4300),
            vec![r3("rdn", R3_0), r3("rm", R3_3)],
        ),
        // A6.7.35 EOR (register) T1: 0100000001 Rm Rdn.
        (
            "eors",
            Pat::One(0xffc0, 0x4040),
            vec![r3("rdn", R3_0), r3("rm", R3_3)],
        ),
        // A6.7.85 MVN (register) T1: 0100001111 Rm Rd.
        (
            "mvns",
            Pat::One(0xffc0, 0x43c0),
            vec![r3("rd", R3_0), r3("rm", R3_3)],
        ),
        // A6.7.67 LSL (immediate) T1: 00000 imm5 Rm Rd.
        (
            "lsls_i5",
            Pat::One(0xf800, 0x0000),
            vec![r3("rd", R3_0), r3("rm", R3_3), imm5()],
        ),
        // A6.7.69 LSR (immediate) T1: 00001 imm5 Rm Rd.
        (
            "lsrs_i5",
            Pat::One(0xf800, 0x0800),
            vec![r3("rd", R3_0), r3("rm", R3_3), imm5()],
        ),
        // A6.7.10 ASR (immediate) T1: 00010 imm5 Rm Rd.
        (
            "asrs_i5",
            Pat::One(0xf800, 0x1000),
            vec![r3("rd", R3_0), r3("rm", R3_3), imm5()],
        ),
        // A6.7.43 LDR (literal) T1: 01001 Rt imm8.
        (
            "ldr_pc",
            Pat::One(0xf800, 0x4800),
            vec![r3("rt", R3_8), imm8()],
        ),
        // A6.7.42 LDR (immediate) T1: 01101 imm5 Rn Rt.
        (
            "ldr_i5",
            Pat::One(0xf800, 0x6800),
            vec![r3("rt", R3_0), r3("rn", R3_3), imm5()],
        ),
        // A6.7.119 STR (immediate) T1: 01100 imm5 Rn Rt.
        (
            "str_i5",
            Pat::One(0xf800, 0x6000),
            vec![r3("rt", R3_0), r3("rn", R3_3), imm5()],
        ),
        // A6.7.45 LDRB (immediate) T1: 01111 imm5 Rn Rt.
        (
            "ldrb_i5",
            Pat::One(0xf800, 0x7800),
            vec![r3("rt", R3_0), r3("rn", R3_3), imm5()],
        ),
        // A6.7.121 STRB (immediate) T1: 01110 imm5 Rn Rt.
        (
            "strb_i5",
            Pat::One(0xf800, 0x7000),
            vec![r3("rt", R3_0), r3("rn", R3_3), imm5()],
        ),
        // A6.7.42 LDR (immediate) T2: 10011 Rt imm8.
        (
            "ldr_sp",
            Pat::One(0xf800, 0x9800),
            vec![r3("rt", R3_8), imm8()],
        ),
        // A6.7.119 STR (immediate) T2: 10010 Rt imm8.
        (
            "str_sp",
            Pat::One(0xf800, 0x9000),
            vec![r3("rt", R3_8), imm8()],
        ),
        // A6.7.5 ADD (SP plus immediate) T2: 101100000 imm7.
        (
            "add_sp_i7",
            Pat::One(0xff80, 0xb000),
            vec![("imm7", 0, 127, &[(0, 7)], false)],
        ),
        // A6.7.134 SUB (SP minus immediate) T1: 101100001 imm7.
        (
            "sub_sp_i7",
            Pat::One(0xff80, 0xb080),
            vec![("imm7", 0, 127, &[(0, 7)], false)],
        ),
        // A6.7.98 PUSH T1: 1011010 M register_list.
        (
            "push",
            Pat::One(0xfe00, 0xb400),
            vec![
                ("regs", 0, 255, I8_0, false),
                ("lr", 0, 1, &[(8, 1)], false),
            ],
        ),
        // A6.7.97 POP T1: 1011110 P register_list.
        (
            "pop",
            Pat::One(0xfe00, 0xbc00),
            vec![
                ("regs", 0, 255, I8_0, false),
                ("pc", 0, 1, &[(8, 1)], false),
            ],
        ),
        // A6.7.12 B T2: 11100 imm11.
        (
            "b",
            Pat::One(0xf800, 0xe000),
            vec![("imm11", -1024, 1023, &[(0, 11)], true)],
        ),
        // A6.7.12 B T1: 1101 cond imm8; cond 14 and 15 are not this row.
        (
            "b_cond",
            Pat::One(0xf000, 0xd000),
            vec![
                ("cond", 0, 13, &[(8, 4)], false),
                ("imm8", -128, 127, I8_0, true),
            ],
        ),
        // A6.7.18 BL T1 (two words; see `Shape::Bl`).
        (
            "bl",
            Pat::Bl,
            vec![("imm24", -(1 << 23), (1 << 23) - 1, &[], true)],
        ),
        // A6.7.20 BX T1: 010001110 Rm 000.
        (
            "bx",
            Pat::One(0xff87, 0x4700),
            vec![("rm", 0, 15, &[(3, 4)], false)],
        ),
        // A6.7.19 BLX (register) T1: 010001111 Rm 000.
        (
            "blx_r",
            Pat::One(0xff87, 0x4780),
            vec![("rm", 0, 15, &[(3, 4)], false)],
        ),
        // A6.7.152 WFI T1.
        ("wfi", Pat::One(0xffff, 0xbf30), vec![]),
        // A6.7.29 CPS T1: 10110110011 im 0 0 0 1 0; I only.
        ("cpsid_i", Pat::One(0xffff, 0xb672), vec![]),
        ("cpsie_i", Pat::One(0xffff, 0xb662), vec![]),
        // A5.2.6 Table A5-8, opcode 1110: permanently undefined; imm8 the low byte.
        ("udf", Pat::One(0xff00, 0xde00), vec![imm8()]),
        // A6.7.87 NOP T1.
        ("nop", Pat::One(0xffff, 0xbf00), vec![]),
    ];
    let mut rows = Vec::with_capacity(defs.len());
    let mut layouts = Vec::with_capacity(defs.len());
    for (name, pattern, fields) in defs {
        rows.push(McRow {
            name: Symbol::new(name),
            operands: fields
                .iter()
                .map(|&(n, lo, hi, _, _)| OperandField {
                    name: Symbol::new(n),
                    lo,
                    hi,
                })
                .collect(),
            words: if matches!(pattern, Pat::One(..)) {
                1
            } else {
                2
            },
            cycles: None,
        });
        let field_layouts = || -> Vec<FieldLayout> {
            fields
                .iter()
                .map(|&(_, _, _, parts, signed)| FieldLayout { parts, signed })
                .collect()
        };
        layouts.push(Layout(match pattern {
            Pat::One(mask, value) => Shape::One {
                mask,
                value,
                fields: field_layouts(),
            },
            Pat::Two(mask, value) => Shape::Two {
                mask,
                value,
                fields: field_layouts(),
            },
            Pat::Bl => Shape::Bl,
        }));
    }
    (rows, layouts)
}
