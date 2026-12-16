//! Thumb table tests, rows 10 to 12 of the first-slice test plan (step A2; quartzite 29.5.4 MC1,
//! MC2; 29.5.7 "Thumb rows of the first slice" and the `mc/<table>/vectors.tsv` case form).
//!
//! Corpus: `conformance/quartzite/_toolchain/mc/thumb/vectors.tsv`, read through `quartzite-corpus`.
//! Each vector cites the Arm ARMv7-M Architecture Reference Manual (`DDI0403C_errata_v3`, section and
//! encoding) and was assembled, test-only, by the LLVM 22.1.8 integrated assembler of rustc 1.98.0 for
//! thumbv7em and thumbv6m (equal bytes on both); see `mc/thumb/README.md`. No encoding was written
//! from memory.
//!
//! Operand values (29.5.7 "Operand values", decision N14-Q237):
//! - a register field is the register number (`r0` = 0, `sp` = 13, `lr` = 14, `pc` = 15);
//! - an immediate field is the value of the encoding field, unscaled (`ldr_i5 imm5=31` is byte offset
//!   124; `lsrs_i5 imm5=0` is a shift of 32, manual A6.4.3 `DecodeImmShift`);
//! - a branch field is the signed offset in halfwords from the branch's PC value (its address + 4):
//!   `b imm11`, `b_cond imm8`, and `bl imm24` (the manual's `S:I1:I2:imm10:imm11`, not the raw `J1 J2`
//!   bits);
//! - `b_cond cond` is the condition number of manual Table A6-1 (EQ = 0 .. LE = 13);
//! - `push regs` / `pop regs` is the 8-bit register list (bit n = rn); `lr` and `pc` are the `M` and `P`
//!   bits, 0 or 1.

use std::collections::{BTreeMap, HashMap};

use quartzite_corpus::{McVector, read_vectors};
use quartzite_mc::{
    Decoded, McError, McInstr, McRow, McTable, Symbol, cycles, decode, encode, thumb,
};

/// The rows of 29.5.7 with their operand fields in the order printed there, and their word count
/// (`bl`, `sdiv`, `udiv`, `smull` and `smlal` are the two-word rows).
const SLICE1_ROWS: &[(&str, &[&str], u8)] = &[
    ("mov_r", &["rd", "rm"], 1),
    ("movs_i8", &["rd", "imm8"], 1),
    ("adds_i8", &["rdn", "imm8"], 1),
    ("subs_i8", &["rdn", "imm8"], 1),
    ("adds_r", &["rd", "rn", "rm"], 1),
    ("subs_r", &["rd", "rn", "rm"], 1),
    ("muls", &["rdn", "rm"], 1),
    ("sdiv", &["rd", "rn", "rm"], 2),
    ("udiv", &["rd", "rn", "rm"], 2),
    ("adcs", &["rdn", "rm"], 1),
    ("sbcs", &["rdn", "rm"], 1),
    ("smull", &["rdlo", "rdhi", "rn", "rm"], 2),
    ("smlal", &["rdlo", "rdhi", "rn", "rm"], 2),
    ("mrs", &["rd", "sysm"], 2),
    ("msr", &["sysm", "rn"], 2),
    ("cmp_i8", &["rn", "imm8"], 1),
    ("cmp_r", &["rn", "rm"], 1),
    ("ands", &["rdn", "rm"], 1),
    ("orrs", &["rdn", "rm"], 1),
    ("eors", &["rdn", "rm"], 1),
    ("mvns", &["rd", "rm"], 1),
    ("lsls_i5", &["rd", "rm", "imm5"], 1),
    ("lsrs_i5", &["rd", "rm", "imm5"], 1),
    ("asrs_i5", &["rd", "rm", "imm5"], 1),
    ("ldr_pc", &["rt", "imm8"], 1),
    ("ldr_i5", &["rt", "rn", "imm5"], 1),
    ("str_i5", &["rt", "rn", "imm5"], 1),
    ("ldrb_i5", &["rt", "rn", "imm5"], 1),
    ("strb_i5", &["rt", "rn", "imm5"], 1),
    ("ldr_sp", &["rt", "imm8"], 1),
    ("str_sp", &["rt", "imm8"], 1),
    ("add_sp_i7", &["imm7"], 1),
    ("sub_sp_i7", &["imm7"], 1),
    ("push", &["regs", "lr"], 1),
    ("pop", &["regs", "pc"], 1),
    ("b", &["imm11"], 1),
    ("b_cond", &["cond", "imm8"], 1),
    ("bl", &["imm24"], 2),
    ("bx", &["rm"], 1),
    ("blx_r", &["rm"], 1),
    ("wfi", &[], 1),
    ("cpsid_i", &[], 1),
    ("cpsie_i", &[], 1),
    ("udf", &["imm8"], 1),
    ("nop", &[], 1),
];

/// MC1: a row whose operand space is at most this is tested exhaustively.
const EXHAUSTIVE_MAX: u128 = 1 << 24;
/// MC1: tuples drawn for a larger row.
const SAMPLED: u32 = 1 << 20;

fn instr(row: &str, ops: impl IntoIterator<Item = (String, i64)>) -> McInstr {
    McInstr {
        row: Symbol::new(row),
        operands: ops.into_iter().map(|(k, v)| (Symbol::new(k), v)).collect(),
    }
}

fn vectors() -> Vec<McVector> {
    let v = read_vectors("thumb").expect("corpus: mc/thumb/vectors.tsv reads");
    assert!(!v.is_empty(), "corpus: mc/thumb/vectors.tsv is empty");
    v
}

fn fmt_words(w: &[u16]) -> String {
    w.iter()
        .map(|x| format!("{x:04x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The number of operand tuples of a row (saturating).
fn space(row: &McRow) -> u128 {
    row.operands.iter().fold(1u128, |acc, f| {
        assert!(
            f.lo <= f.hi,
            "row {}: field {} has lo > hi",
            row.name,
            f.name
        );
        let n = u128::try_from(i128::from(f.hi) - i128::from(f.lo) + 1).expect("lo <= hi");
        acc.saturating_mul(n)
    })
}

/// Every operand tuple of a row, in odometer order (last field fastest).
fn for_each_tuple(row: &McRow, mut f: impl FnMut(&McInstr)) {
    let fields = &row.operands;
    let mut cur: Vec<i64> = fields.iter().map(|x| x.lo).collect();
    loop {
        let i = instr(
            row.name.as_str(),
            fields
                .iter()
                .zip(&cur)
                .map(|(fd, v)| (fd.name.as_str().to_owned(), *v)),
        );
        f(&i);
        // Advance.
        let mut k = fields.len();
        loop {
            if k == 0 {
                return;
            }
            k -= 1;
            if cur[k] < fields[k].hi {
                cur[k] += 1;
                for (j, c) in cur.iter_mut().enumerate().skip(k + 1) {
                    *c = fields[j].lo;
                }
                break;
            }
        }
    }
}

/// One 32-bit word of a `regolith_rng` stream: `draw_u` is `(2w + 1) / 2^33`, printed canonically as
/// a 33-digit decimal fraction (the denominator divides 10^33 and the numerator is odd).
fn draw_word(s: &mut regolith_rng::Philox4x32_10) -> u64 {
    let x = regolith_rng::draw_u(s).to_canonical();
    let frac = x
        .strip_prefix("0.")
        .unwrap_or_else(|| panic!("draw_u printed `{x}`"));
    assert_eq!(frac.len(), 33, "draw_u printed `{x}`");
    let d: u128 = frac.parse().expect("decimal digits");
    let five33 = 5u128.pow(33);
    assert_eq!(d % five33, 0, "draw_u printed `{x}`");
    let odd = d / five33;
    u64::try_from((odd - 1) / 2).expect("a 32-bit word")
}

/// The MC1 sample of a row larger than 2^24: every combination of each field's least, greatest, zero,
/// one and sign-boundary values (those inside its range), then 2^20 tuples of the stream
/// `regolith_rng::stream(1, 0, "mc1.<table>.<row>")`.
fn for_each_sampled(table: &McTable, row: &McRow, mut f: impl FnMut(&McInstr)) {
    let fields = &row.operands;
    let picks: Vec<Vec<i64>> = fields
        .iter()
        .map(|fd| {
            let mut v = vec![fd.lo, fd.hi, 0, 1, -1];
            if fd.lo < 0 {
                // Sign boundaries of a signed field: the values around zero and the extremes.
                v.extend([fd.lo + 1, fd.hi - 1]);
            }
            v.retain(|x| (fd.lo..=fd.hi).contains(x));
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();
    let mut idx = vec![0usize; fields.len()];
    'outer: loop {
        f(&instr(
            row.name.as_str(),
            fields
                .iter()
                .enumerate()
                .map(|(j, fd)| (fd.name.as_str().to_owned(), picks[j][idx[j]])),
        ));
        let mut k = fields.len();
        loop {
            if k == 0 {
                break 'outer;
            }
            k -= 1;
            if idx[k] + 1 < picks[k].len() {
                idx[k] += 1;
                for x in idx.iter_mut().skip(k + 1) {
                    *x = 0;
                }
                break;
            }
        }
    }
    let mut s = regolith_rng::stream(1, 0, &format!("mc1.{}.{}", table.name(), row.name));
    for _ in 0..SAMPLED {
        let ops: Vec<(String, i64)> = fields
            .iter()
            .map(|fd| {
                let span = u128::try_from(i128::from(fd.hi) - i128::from(fd.lo) + 1).expect("span");
                let w = (u128::from(draw_word(&mut s)) << 32) | u128::from(draw_word(&mut s));
                let off = i128::try_from(w % span).expect("span fits");
                let v = i64::try_from(i128::from(fd.lo) + off).expect("inside the range");
                (fd.name.as_str().to_owned(), v)
            })
            .collect();
        f(&instr(row.name.as_str(), ops));
    }
}

fn for_each_mc1(table: &McTable, row: &McRow, f: impl FnMut(&McInstr)) {
    if space(row) <= EXHAUSTIVE_MAX {
        for_each_tuple(row, f);
    } else {
        for_each_sampled(table, row, f);
    }
}

/// Row 10 (MC1, 29.5.7 `vectors.tsv`): every row of 29.5.7 is in the table with its fields in the
/// printed order; every table row has at least one sourced vector; every vector names a table row with
/// exactly its fields, cites the manual, encodes to its words and decodes back.
#[test]
fn each_row_has_a_sourced_vector_that_encodes_and_decodes() {
    let t = thumb();
    assert_eq!(t.name().as_str(), "thumb", "the table is named `thumb`");
    for (name, fields, words) in SLICE1_ROWS {
        let row = t
            .row(name)
            .unwrap_or_else(|| panic!("29.5.7 row `{name}` is not in the Thumb table"));
        let got: Vec<&str> = row.operands.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(&got, fields, "row `{name}`: operand fields in 29.5.7 order");
        assert_eq!(row.words, *words, "row `{name}`: word count");
    }
    let vs = vectors();
    for row in t.rows() {
        assert!(
            vs.iter().any(|v| v.row == row.name.as_str()),
            "MC1: table row `{}` has no sourced vector in mc/thumb/vectors.tsv",
            row.name
        );
    }
    for (n, v) in vs.iter().enumerate() {
        let at = format!("vectors.tsv:{} `{}` {:?}", n + 1, v.row, v.operands);
        assert!(
            v.source.contains("DDI0403"),
            "{at}: the source cites the ARMv7-M Architecture Reference Manual"
        );
        let row = t
            .row(&v.row)
            .unwrap_or_else(|| panic!("{at}: no table row of that name"));
        let mut want_fields: Vec<&str> = row.operands.iter().map(|f| f.name.as_str()).collect();
        want_fields.sort_unstable();
        let got_fields: Vec<&str> = v.operands.keys().map(String::as_str).collect();
        assert_eq!(got_fields, want_fields, "{at}: operand names");
        assert_eq!(
            v.words.len(),
            usize::from(row.words),
            "{at}: word count of the row"
        );
        let i = instr(&v.row, v.operands.clone());
        let enc = encode(t, &i).unwrap_or_else(|e| panic!("{at}: encode failed: {e:?}"));
        assert_eq!(
            fmt_words(&enc),
            fmt_words(&v.words),
            "{at}: encode against the manual-sourced words"
        );
        let expect = Decoded::Row {
            instr: i.clone(),
            words: row.words,
        };
        assert_eq!(decode(t, &v.words), expect, "{at}: decode of the words");
        // A trailing word that is not part of the instruction is not read.
        let mut longer = v.words.clone();
        longer.push(0xbf00);
        assert_eq!(
            decode(t, &longer),
            expect,
            "{at}: decode reads only its own words"
        );
    }
}

/// Row 11 (MC1): for every row and every operand tuple of its ranges (exhaustive up to 2^24 tuples,
/// else the boundary and stream sample), `decode(encode(i)) == i` with the row's word count. Values
/// one outside a field's range, a missing field and an unknown row are refused by `encode`.
#[test]
fn decode_of_encode_is_identity_over_every_row_and_operand() {
    let t = thumb();
    assert!(!t.rows().is_empty(), "the Thumb table has rows");
    for row in t.rows() {
        let mut n: u64 = 0;
        for_each_mc1(t, row, |i| {
            n += 1;
            let w = encode(t, i).unwrap_or_else(|e| panic!("encode {i:?}: {e:?}"));
            assert_eq!(w.len(), usize::from(row.words), "encode {i:?}: word count");
            let d = decode(t, &w);
            let ok =
                matches!(&d, Decoded::Row { instr, words } if instr == i && *words == row.words);
            assert!(
                ok,
                "MC1: decode(encode({i:?})) = {d:?} from {}",
                fmt_words(&w)
            );
        });
        assert!(n >= 1, "row {}: no tuple tested", row.name);

        // Refusals.
        let base: BTreeMap<String, i64> = row
            .operands
            .iter()
            .map(|f| (f.name.as_str().to_owned(), f.lo))
            .collect();
        for f in &row.operands {
            for bad in [f.lo.checked_sub(1), f.hi.checked_add(1)]
                .into_iter()
                .flatten()
            {
                let mut ops = base.clone();
                ops.insert(f.name.as_str().to_owned(), bad);
                assert_eq!(
                    encode(t, &instr(row.name.as_str(), ops)),
                    Err(McError::OperandOutOfRange(f.name.clone())),
                    "row {} field {} = {bad}",
                    row.name,
                    f.name
                );
            }
            let mut ops = base.clone();
            ops.remove(f.name.as_str());
            assert_eq!(
                encode(t, &instr(row.name.as_str(), ops)),
                Err(McError::OperandMissing(f.name.clone())),
                "row {} without field {}",
                row.name,
                f.name
            );
        }
    }
    assert_eq!(
        encode(t, &instr("no_such_row", Vec::new())),
        Err(McError::RowUnknown)
    );
}

/// Row 12 (MC2): exhaustive over all 65536 first words. The encodings of every row (exhaustive over
/// operand ranges) are unique across the table and no one-word encoding is the first word of a
/// two-word row; a word that is a one-word encoding decodes to exactly that instruction; a word that
/// is the first word of a two-word row decodes, with a second word of that row, to the instruction
/// that encodes to both; every other word is `undefined`, whatever follows it.
#[test]
fn every_16_bit_word_decodes_to_one_row_or_undefined() {
    let t = thumb();
    let mut one: HashMap<u16, McInstr> = HashMap::new();
    let mut first: HashMap<u16, u16> = HashMap::new();
    for row in t.rows() {
        assert!(
            space(row) <= EXHAUSTIVE_MAX,
            "row {}: operand space above 2^24; MC2 here enumerates encodings exhaustively",
            row.name
        );
        for_each_tuple(row, |i| {
            let w = encode(t, i).unwrap_or_else(|e| panic!("encode {i:?}: {e:?}"));
            match w.as_slice() {
                [a] => {
                    if let Some(prev) = one.insert(*a, i.clone()) {
                        panic!("MC2: {prev:?} and {i:?} both encode to {a:04x}");
                    }
                }
                [a, b] => {
                    first.entry(*a).or_insert(*b);
                }
                other => panic!("encode {i:?}: {} words", other.len()),
            }
        });
    }
    for w in one.keys() {
        assert!(
            !first.contains_key(w),
            "MC2: {w:04x} is a one-word encoding and the first word of a two-word row"
        );
    }
    let mut counts = [0u32; 3];
    for w in 0..=u16::MAX {
        if let Some(i) = one.get(&w) {
            counts[0] += 1;
            let want = Decoded::Row {
                instr: i.clone(),
                words: 1,
            };
            assert_eq!(decode(t, &[w]), want, "MC2: word {w:04x}");
            assert_eq!(decode(t, &[w, 0x0000]), want, "MC2: word {w:04x} then 0000");
        } else if let Some(&s) = first.get(&w) {
            counts[1] += 1;
            match decode(t, &[w, s]) {
                Decoded::Row { instr, words: 2 } => {
                    let back =
                        encode(t, &instr).unwrap_or_else(|e| panic!("encode {instr:?}: {e:?}"));
                    assert_eq!(
                        back,
                        vec![w, s],
                        "MC2: {w:04x} {s:04x} decodes to {instr:?}"
                    );
                }
                d => panic!("MC2: {w:04x} {s:04x} decodes to {d:?}, want a two-word row"),
            }
        } else {
            counts[2] += 1;
            for tail in [&[][..], &[0x0000][..], &[0xffff][..]] {
                let mut ws = vec![w];
                ws.extend_from_slice(tail);
                assert_eq!(
                    decode(t, &ws),
                    Decoded::Undefined,
                    "MC2: word {w:04x} (then {tail:?}) is in no row's encodings"
                );
            }
        }
    }
    assert_eq!(counts.iter().sum::<u32>(), 65536);
    assert!(counts[0] > 0, "MC2: some one-word encodings exist");
}

/// A cycle row is read from a cited document section or is absent; no row of the slice 1 Thumb table
/// cites one, so `cycles` is `None` for every row and no time bound that reads it is `proved`
/// (29.5.4). An unknown row has no cycles either.
#[test]
fn cycles_come_only_from_a_sourced_row() {
    let t = thumb();
    for row in t.rows() {
        let got = cycles(t, &instr(row.name.as_str(), []));
        assert_eq!(got, row.cycles, "{}: cycles is the row's own", row.name);
        if let Some(c) = &got {
            assert!(
                !c.source.is_empty(),
                "{}: a cycle row without a source",
                row.name
            );
            assert!(c.lo <= c.hi, "{}: lo above hi", row.name);
        }
        assert!(got.is_none(), "{}: slice 1 cites no cycle source", row.name);
    }
    assert_eq!(cycles(t, &instr("no_such_row", [])), None);
}
