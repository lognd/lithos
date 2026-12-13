//! `quartzite-mc`: the instruction tables (lithos 14.4 IC-OBJ; quartzite 29.5.4, 29.5.7 Thumb rows).
//!
//! One table per instruction set drives the encoder (MC1), the stage-9 decoder (MC2), the LI5 emulator
//! and the cycle rows of 21.3. Depends on `regolith-diag` only; the table reads no stage.
//!
//! Shape frozen from IC-OBJ; the row type is this crate's choice (IP-10). Each row carries a private
//! bit layout (see `layout`); encode places the fields, decode matches the fixed bits and reads them
//! back, so `decode` is a function of the bits alone (29.5.7) and the table has no other copy of an
//! encoding.

mod layout;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use layout::Layout;

pub use regolith_diag::Symbol;

/// One operand field of a row, with its closed range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandField {
    /// The field name (`rd`, `imm8`, ..).
    pub name: Symbol,
    /// Least value.
    pub lo: i64,
    /// Greatest value.
    pub hi: i64,
}

/// A cycle row and its `source` (21.3, decision N14-Q215).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CycleRow {
    /// Least cycles.
    pub lo: u32,
    /// Greatest cycles.
    pub hi: u32,
    /// The document section the row was read from.
    pub source: String,
}

/// One row of a table: a mnemonic of the table's own (MC4) with its operand fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McRow {
    /// The row name (`movs_i8`, `bl`, ..).
    pub name: Symbol,
    /// Operand fields, in the order of 29.5.7.
    pub operands: Vec<OperandField>,
    /// 16-bit words of the encoding (1 or 2).
    pub words: u8,
    /// The cycle row, when it has a `source`.
    pub cycles: Option<CycleRow>,
}

/// One instruction table (29.5.4): rows, relocation kinds, pad bytes, veneer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McTable {
    name: Symbol,
    rows: Vec<McRow>,
    reloc_kinds: Vec<Symbol>,
    pad: Vec<u8>,
    veneer: Option<Symbol>,
    /// One layout per row, in row order.
    layouts: Vec<Layout>,
}

impl McTable {
    /// The table name (`thumb`).
    pub fn name(&self) -> &Symbol {
        &self.name
    }

    /// Every row, in table order.
    pub fn rows(&self) -> &[McRow] {
        &self.rows
    }

    /// The row of that name.
    pub fn row(&self, name: &str) -> Option<&McRow> {
        self.index(name).map(|k| &self.rows[k])
    }

    fn index(&self, name: &str) -> Option<usize> {
        self.rows.iter().position(|r| r.name.as_str() == name)
    }

    /// The relocation kinds of the architecture (OB5); the absolute kind among them.
    pub fn reloc_kinds(&self) -> &[Symbol] {
        &self.reloc_kinds
    }

    /// The pad bytes (a `pad` row of `block_map` holds these).
    pub fn pad(&self) -> &[u8] {
        &self.pad
    }

    /// The veneer row (LK5), when the architecture has one.
    pub fn veneer(&self) -> Option<&Symbol> {
        self.veneer.as_ref()
    }
}

/// The Thumb table (ARMv6-M and ARMv7E-M integer rows of 29.5.7 in slice 1).
pub fn thumb() -> &'static McTable {
    static T: OnceLock<McTable> = OnceLock::new();
    T.get_or_init(|| {
        let (rows, layouts) = layout::thumb_rows();
        McTable {
            name: Symbol::new("thumb"),
            rows,
            // 29.5.7 (decision N14-Q237): `abs32` is the absolute kind.
            reloc_kinds: vec![Symbol::new("abs32"), Symbol::new("bl")],
            // The `nop` word, little-endian.
            pad: vec![0x00, 0xbf],
            // Not written in slice 1 (stage S3, LK5).
            veneer: None,
            layouts,
        }
    })
}

/// One instruction: a row and its operand values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McInstr {
    /// The row name.
    pub row: Symbol,
    /// Operand values by field name.
    pub operands: BTreeMap<Symbol, i64>,
}

/// Why an instruction cannot be encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McError {
    /// No row of that name.
    RowUnknown,
    /// A field of the row has no value.
    OperandMissing(Symbol),
    /// A value lies outside its field's range.
    OperandOutOfRange(Symbol),
}

/// The result of decoding (MC2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decoded {
    /// One row, and how many words it read.
    Row {
        /// The instruction.
        instr: McInstr,
        /// 1 or 2.
        words: u8,
    },
    /// No row.
    Undefined,
}

/// Encode one instruction (MC1).
///
/// # Errors
/// [`McError`] on an unknown row, a missing operand or one out of range.
pub fn encode(table: &McTable, i: &McInstr) -> Result<Vec<u16>, McError> {
    let k = table.index(i.row.as_str()).ok_or(McError::RowUnknown)?;
    let row = &table.rows[k];
    let mut vals = Vec::with_capacity(row.operands.len());
    for f in &row.operands {
        let v = *i
            .operands
            .get(&f.name)
            .ok_or_else(|| McError::OperandMissing(f.name.clone()))?;
        if v < f.lo || v > f.hi {
            return Err(McError::OperandOutOfRange(f.name.clone()));
        }
        vals.push(v);
    }
    Ok(table.layouts[k].encode(&vals))
}

/// Decode the instruction at the start of `words`; reads one or two words (MC2).
pub fn decode(table: &McTable, words: &[u16]) -> Decoded {
    for (row, lay) in table.rows.iter().zip(&table.layouts) {
        let Some(vals) = lay.decode(words) else {
            continue;
        };
        let in_range = row
            .operands
            .iter()
            .zip(&vals)
            .all(|(f, v)| (f.lo..=f.hi).contains(v));
        if !in_range {
            // `b_cond` with `cond` 14 or 15 is not that row (29.5.7); 14 is `udf`.
            continue;
        }
        let operands = row
            .operands
            .iter()
            .zip(vals)
            .map(|(f, v)| (f.name.clone(), v))
            .collect();
        return Decoded::Row {
            instr: McInstr {
                row: row.name.clone(),
                operands,
            },
            words: row.words,
        };
    }
    Decoded::Undefined
}

/// The cycle row of an instruction; `None` when the row has no `source`, so no bound that reads it is
/// `proved`.
pub fn cycles(table: &McTable, i: &McInstr) -> Option<CycleRow> {
    table.row(i.row.as_str()).and_then(|r| r.cycles.clone())
}
