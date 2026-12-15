//! `Obj@1` records written by `native_thumb` (test plan v0 rows 19, 21, 22, 23, 33; slice 1 steps
//! A3, A4, A5).
//!
//! Spec: quartzite 29.5.2 (OB1, OB2, OB4, OB5, OB6, OB7; row kinds of a code section), 29.5.4 (`mc`
//! table: relocation kinds, pad bytes), 29.5.7 (Record encoding, `e2e` case form, Thumb rows); lithos
//! 14.4 IC-OBJ (`validate_obj`, `Backend::lower`). Every expected value comes from those rules or from
//! the corpus (`conformance/quartzite/_toolchain/e2e/`).
//!
//! Offsets (29.5.2 Offsets, decision N14-Q236): a `block_map`, `calls`, `windows`, `contracts` or
//! `lines` offset counts from the start of the section that holds the function's `symbols[]` row.
//! Relocation kinds and pad bytes of the Thumb table: 29.5.7 (decision N14-Q237).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_lir::{
    BoundKind, ForeignSym, LirFn, LirTy, LirUnit, Op, Symbol, Terminator, VerifiedBuild,
    parse_unit, verify_all,
};
use quartzite_mc::{Decoded, McInstr, McTable, decode, thumb};
use quartzite_native::{Backend, InstructionRow, native_thumb_with};
use quartzite_obj::{
    Binding, BlockEnd, BlockRow, Obj, ObjReloc, ObjRule, ObjSection, ObjSymbol, Provenance,
    RowKind, SectionContents, SectionKind, SymKind, obj_to_json, validate_obj,
};

// ---------------------------------------------------------------------------------------------
// Corpus to IC-LIR values (the corpus crate returns plain values; lithos 14.2.2).

fn ty(s: &str) -> LirTy {
    match s {
        "i1" => LirTy::I1,
        "i8" => LirTy::I8,
        "i16" => LirTy::I16,
        "i32" => LirTy::I32,
        "i64" => LirTy::I64,
        "f32" => LirTy::F32,
        "f64" => LirTy::F64,
        _ => panic!("corpus: `{s}` is no LIR@1 type"),
    }
}

/// The units of a case directory, parsed, in `unit_order`.
fn units(dir: &Path) -> Vec<LirUnit> {
    corpus::read_units(dir)
        .unwrap_or_else(|e| panic!("corpus: {e}"))
        .into_iter()
        .map(|(name, bytes)| {
            parse_unit(&bytes).unwrap_or_else(|r| panic!("{}: unit {name}: {r:?}", dir.display()))
        })
        .collect()
}

/// `build.toml` `foreign`; a 41.10a symbol has `space_bits` 32 in this edition (29.5.1, decision
/// N14-Q235).
fn foreign(dir: &Path) -> Vec<ForeignSym> {
    let b = corpus::read_build(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    b.foreign
        .iter()
        .map(|f| ForeignSym {
            sym: Symbol::new(f.sym.as_str()),
            params: f.params.iter().map(|p| ty(p)).collect(),
            result: f.result.as_deref().map(ty),
            space_bits: 32,
        })
        .collect()
}

/// One `e2e` build: its name, units and 41.10a symbols.
struct Build {
    name: String,
    units: Vec<LirUnit>,
    foreign: Vec<ForeignSym>,
}

/// Every `e2e` case (the builds that slice 1 lowers); `e2e/skeleton` must be among them (29.5.7).
fn e2e_builds() -> Vec<Build> {
    let cs = corpus::cases(CaseKind::E2e);
    assert!(
        cs.iter().any(|c| c.name == "skeleton"),
        "corpus: e2e/skeleton (29.5.7) is missing"
    );
    cs.iter()
        .map(|c| {
            let us = units(&c.path);
            let fs = foreign(&c.path);
            Build {
                name: c.name.clone(),
                units: us,
                foreign: fs,
            }
        })
        .collect()
}

fn table() -> &'static McTable {
    thumb()
}

/// The `instructions` record of the Cortex-M4 fixture (`_fixtures/g4/cortex_m4.qzp`).
fn cortex_m4_rows() -> Vec<InstructionRow> {
    // smull and smlal: placeholder cycles, not verified (this test checks code and trace, not timing)
    [
        ("muls", 1, 1),
        ("sdiv", 2, 12),
        ("udiv", 2, 12),
        ("smull", 1, 1),
        ("smlal", 1, 1),
    ]
        .into_iter()
        .map(|(row, cycles_lo, cycles_hi)| InstructionRow {
            row: Symbol::new(row),
            cycles_lo,
            cycles_hi,
        })
        .collect()
}

/// Lower every unit of a build with `native_thumb_with`, in unit order.
fn lower_all(b: &Build) -> Vec<Obj> {
    let vb: VerifiedBuild<'_> = verify_all(&b.units, &b.foreign)
        .unwrap_or_else(|r| panic!("e2e/{}: verify_all refused: {r:?}", b.name));
    let be = native_thumb_with(&cortex_m4_rows());
    b.units
        .iter()
        .map(|u| {
            be.lower(&vb, u, table())
                .unwrap_or_else(|d| panic!("e2e/{}: lower {}: {d:?}", b.name, u.name))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Record helpers.

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

/// The `symbols[]` row of a function.
fn fn_symbol<'a>(o: &'a Obj, func: &Symbol) -> &'a ObjSymbol {
    let rows: Vec<&ObjSymbol> = o
        .symbols
        .iter()
        .filter(|s| &s.name == func && s.kind == SymKind::Fn)
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "{}: function {func} has one symbols[] row of kind fn",
        o.unit
    );
    rows[0]
}

fn section<'a>(o: &'a Obj, name: &Symbol) -> &'a ObjSection {
    o.sections
        .iter()
        .find(|s| &s.name == name)
        .unwrap_or_else(|| panic!("{}: no section {name}", o.unit))
}

fn section_bytes<'a>(o: &'a Obj, name: &Symbol) -> &'a [u8] {
    let s = section(o, name);
    match &s.contents {
        SectionContents::Bytes(b) => b,
        SectionContents::Size(_) => panic!("{}: section {name} holds no bytes", o.unit),
    }
}

/// The bytes of a function's section (`block_map` offsets count from its start, 29.5.2 Offsets).
fn fn_bytes<'a>(o: &'a Obj, func: &Symbol) -> &'a [u8] {
    let s = fn_symbol(o, func);
    let sec = section(o, &s.section);
    assert_eq!(
        sec.kind,
        SectionKind::Code,
        "{}: function {func} lies in a code section",
        o.unit
    );
    section_bytes(o, &s.section)
}

fn rows_of<'a>(o: &'a Obj, func: &Symbol) -> Vec<&'a BlockRow> {
    o.block_map.iter().filter(|r| &r.func == func).collect()
}

/// One decoded instruction of a `block` row: its offset, the row it lies in, the instruction.
struct At {
    offset: u64,
    row: usize,
    last: bool,
    instr: McInstr,
}

fn usize_of(n: u64) -> usize {
    usize::try_from(n).expect("offset fits usize")
}

/// Decode every `block` row of a function with the table (29.5.3 AN3: stage 9 decodes `block` and
/// `veneer` rows and no `pool` or `pad` row). Each row must decode to whole instructions that end at
/// the row's end.
fn decode_fn(o: &Obj, func: &Symbol, table: &McTable) -> Vec<At> {
    let bytes = fn_bytes(o, func);
    let mut out = Vec::new();
    for (i, r) in o.block_map.iter().enumerate() {
        if &r.func != func || r.kind != RowKind::Block {
            continue;
        }
        let lo = usize_of(r.offset);
        let hi = usize_of(r.offset + r.size);
        assert!(
            hi <= bytes.len(),
            "{}: row {r:?} lies past its section",
            o.unit
        );
        assert!(
            (hi - lo).is_multiple_of(2),
            "{}: Thumb row {r:?} is whole halfwords",
            o.unit
        );
        let words: Vec<u16> = bytes[lo..hi]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let mut k = 0usize;
        while k < words.len() {
            match decode(table, &words[k..]) {
                Decoded::Row { instr, words: n } => {
                    let n = usize::from(n);
                    assert!(n >= 1, "decode read no word");
                    assert!(
                        k + n <= words.len(),
                        "{}: an instruction straddles the end of row {r:?}",
                        o.unit
                    );
                    out.push(At {
                        offset: r.offset + 2 * k as u64,
                        row: i,
                        last: k + n == words.len(),
                        instr,
                    });
                    k += n;
                }
                Decoded::Undefined => panic!(
                    "{}: undefined word {:#06x} at offset {} of row {r:?}",
                    o.unit,
                    words[k],
                    r.offset + 2 * k as u64
                ),
            }
        }
    }
    out
}

fn operand(i: &McInstr, name: &str) -> i64 {
    *i.operands
        .get(&sym(name))
        .unwrap_or_else(|| panic!("row {} has no operand {name}", i.row))
}

/// The blocks of a function reached from `b0` (29.5.2 OB2).
fn reached_blocks(f: &LirFn) -> BTreeSet<u32> {
    let mut seen = BTreeSet::new();
    let mut todo = vec![0u32];
    while let Some(b) = todo.pop() {
        if !seen.insert(b) {
            continue;
        }
        let blk = f
            .blocks
            .iter()
            .find(|x| x.id == b)
            .unwrap_or_else(|| panic!("@{}: no block b{b}", f.sym));
        match &blk.term {
            Terminator::Jump(t) => todo.push(t.block),
            Terminator::Br {
                then, otherwise, ..
            } => {
                todo.push(then.block);
                todo.push(otherwise.block);
            }
            Terminator::Ret(_) | Terminator::Trap(_) => {}
        }
    }
    seen
}

/// The calls of a function in `LIR@1`, each as its closed target set.
fn lir_calls(f: &LirFn) -> Vec<Vec<Symbol>> {
    f.blocks
        .iter()
        .flat_map(|b| b.instrs.iter())
        .filter_map(|i| match &i.op {
            Op::Call { callee, .. } => Some(vec![callee.clone()]),
            Op::CallSet { targets, .. } => Some(targets.clone()),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Row 19 (OB5).

/// A first-party record with no code section: one `rodata` word that holds the address of an object
/// of the same unit, through one relocation of kind `kind`. OB1 and OB4 read code only, and OB2 and
/// OB7 need the unit (passed `None`), so OB5 is the only rule the kind can break.
fn hand_written(kind: Symbol) -> Obj {
    let sec = sym("rodata.table");
    Obj {
        unit: sym("hand"),
        arch: sym("thumbv7em"),
        context: Some(sym("main")),
        provenance: Provenance::FirstParty,
        sections: vec![ObjSection {
            name: sec.clone(),
            kind: SectionKind::Rodata,
            place: sym("default"),
            align: 4,
            contents: SectionContents::Bytes(vec![0, 0, 0, 0]),
        }],
        symbols: vec![ObjSymbol {
            name: sym("table"),
            section: sec.clone(),
            offset: 0,
            size: 4,
            kind: SymKind::Object,
            binding: Binding::Global,
            root: false,
        }],
        relocs: vec![ObjReloc {
            section: sec,
            offset: 0,
            kind,
            symbol: sym("table"),
            addend: 0,
        }],
        frames: Vec::new(),
        block_map: Vec::new(),
        calls: Vec::new(),
        windows: Vec::new(),
        contracts: Vec::new(),
        lines: Vec::new(),
    }
}

const NOT_A_KIND: &str = "no_such_relocation_kind";

/// Row 19 (29.5.2 OB5: "a relocation kind outside the architecture's table fails validation"). A
/// hand-written record whose one relocation names a kind the Thumb table lacks is refused with OB5
/// alone; the same record with a kind of the table is not refused for OB5. Then the backend's own
/// record of the skeleton's startup unit (its `vectors` item holds two `addr` words, so it has
/// relocations, 29.5.7) validates clean, and with one relocation kind changed it fails OB5.
#[test]
fn a_relocation_kind_outside_the_table_fails_validation_ob5() {
    let t = table();
    assert!(
        !t.reloc_kinds().is_empty(),
        "29.5.4: the Thumb table lists relocation kinds (OB5; the absolute kind among them)"
    );
    assert!(
        !t.reloc_kinds().iter().any(|k| k.as_str() == NOT_A_KIND),
        "test premise: `{NOT_A_KIND}` is no kind of the table"
    );

    let bad = hand_written(sym(NOT_A_KIND));
    assert_eq!(
        validate_obj(&bad, None, t),
        vec![ObjRule::OB5],
        "a relocation kind outside the table is OB5 and nothing else"
    );
    for k in t.reloc_kinds() {
        let good = hand_written(k.clone());
        assert!(
            !validate_obj(&good, None, t).contains(&ObjRule::OB5),
            "kind {k} is a row of the table: not OB5"
        );
    }

    // The backend's record of a unit with relocations.
    let b = e2e_builds()
        .into_iter()
        .find(|b| b.name == "skeleton")
        .expect("e2e/skeleton");
    let objs = lower_all(&b);
    let (u, o) = b
        .units
        .iter()
        .zip(&objs)
        .find(|(u, _)| u.name.as_str() == "startup")
        .expect("skeleton unit startup");
    assert!(
        o.relocs.len() >= 2,
        "skeleton startup: `vectors` holds two `addr` words, each a data relocation (29.5.2)"
    );
    for r in &o.relocs {
        assert!(
            t.reloc_kinds().contains(&r.kind),
            "skeleton startup: relocation {r:?} names a kind of the table (OB5)"
        );
    }
    assert_eq!(
        validate_obj(o, Some(u), t),
        Vec::<ObjRule>::new(),
        "skeleton startup: the backend's record validates"
    );
    let mut lied = o.clone();
    lied.relocs[0].kind = sym(NOT_A_KIND);
    assert!(
        validate_obj(&lied, Some(u), t).contains(&ObjRule::OB5),
        "skeleton startup with one relocation kind outside the table: OB5"
    );
}

// ---------------------------------------------------------------------------------------------
// Row 21 (OB1, OB2).

/// Row 21 (29.5.2 OB1: every byte of a first-party code section lies in exactly one `block_map`
/// row; OB2: every block reached from a root has a row, every `bound` and `window` row is carried).
/// Over every unit of every `e2e` build: byte coverage counted directly, the row-kind field rules of
/// 29.5.2 and 29.5.7 (`block` absent and `end` absent on `pool` and `pad`), `pad` bytes are the
/// table's, and `validate_obj` reports neither rule.
#[test]
fn every_code_byte_lies_in_one_block_map_row() {
    let t = table();
    for b in e2e_builds() {
        let objs = lower_all(&b);
        for (u, o) in b.units.iter().zip(&objs) {
            let what = format!("e2e/{} unit {}", b.name, u.name);

            // Row-kind field rules.
            for r in &o.block_map {
                fn_symbol(o, &r.func);
                assert!(r.size > 0, "{what}: empty row {r:?}");
                match r.kind {
                    RowKind::Block => {
                        assert!(r.block.is_some(), "{what}: block row without block {r:?}");
                        assert!(r.end.is_some(), "{what}: block row without end {r:?}");
                    }
                    RowKind::Pool | RowKind::Pad => {
                        assert!(r.block.is_none(), "{what}: {r:?} names a block");
                        assert!(r.end.is_none(), "{what}: {r:?} has an end");
                        assert!(r.bound.is_none(), "{what}: {r:?} has a bound");
                    }
                }
            }

            // OB1: count the rows over each byte of each code section.
            for s in o.sections.iter().filter(|s| s.kind == SectionKind::Code) {
                let SectionContents::Bytes(bytes) = &s.contents else {
                    panic!("{what}: code section {} holds no bytes", s.name);
                };
                let fns: BTreeSet<&Symbol> = o
                    .symbols
                    .iter()
                    .filter(|y| y.section == s.name && y.kind == SymKind::Fn)
                    .map(|y| &y.name)
                    .collect();
                let mut count = vec![0u32; bytes.len()];
                for r in o.block_map.iter().filter(|r| fns.contains(&r.func)) {
                    let lo = usize_of(r.offset);
                    let hi = usize_of(r.offset + r.size);
                    assert!(
                        hi <= bytes.len(),
                        "{what}: row {r:?} lies past section {}",
                        s.name
                    );
                    for c in &mut count[lo..hi] {
                        *c += 1;
                    }
                    if r.kind == RowKind::Pad {
                        let pad = t.pad();
                        assert!(!pad.is_empty(), "29.5.4: the table states its pad bytes");
                        for (j, byte) in bytes[lo..hi].iter().enumerate() {
                            assert_eq!(
                                *byte,
                                pad[j % pad.len()],
                                "{what}: pad row {r:?} holds the table's pad bytes"
                            );
                        }
                    }
                }
                for (off, c) in count.iter().enumerate() {
                    assert_eq!(
                        *c, 1,
                        "{what}: byte {off} of code section {} lies in {c} block_map rows (OB1)",
                        s.name
                    );
                }
            }

            // OB2: reached blocks have a block row; bound and window rows are carried.
            for f in &u.fns {
                for k in reached_blocks(f) {
                    assert!(
                        o.block_map.iter().any(|r| r.func == f.sym
                            && r.kind == RowKind::Block
                            && r.block == Some(k)),
                        "{what}: @{} b{k} is reached and has no block row (OB2)",
                        f.sym
                    );
                }
            }
            for br in &u.bounds {
                assert!(
                    o.block_map.iter().any(|r| r.func == br.func
                        && r.block == Some(br.block)
                        && r.bound.as_ref() == Some(&br.bound)),
                    "{what}: bound @{} b{} is not carried (OB2)",
                    br.func,
                    br.block
                );
            }
            for w in &u.windows {
                assert!(
                    o.windows
                        .iter()
                        .any(|x| x.func == w.func && x.id == w.id && x.kind == w.kind),
                    "{what}: window @{} w{} is not carried (OB2)",
                    w.func,
                    w.id
                );
            }

            let v = validate_obj(o, Some(u), t);
            assert!(
                !v.contains(&ObjRule::OB1) && !v.contains(&ObjRule::OB2),
                "{what}: validate_obj reports {v:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Row 22 (OB4).

/// Row 22 (29.5.2 OB4: every call instruction has a `calls` row; an indirect branch is a call with a
/// `calls` row or the return of a row whose `end` is `ret`; no other exists. OB7: a call in `LIR@1`
/// is a call instruction in the object). Over every `e2e` unit: each function has one `calls` row per
/// `LIR@1` call with that call's target set; decoding every `block` row, each `bl` and `blx_r` sits at
/// a `calls` row offset and each `calls` row at one of them; `bx` (of `lr`, 29.5.2 return shapes) and
/// a `pop` that loads `pc` occur only as the last instruction of a row whose `end` is `ret`; no
/// `mov_r` writes `pc`. `validate_obj` does not report OB4.
#[test]
fn every_call_has_a_calls_row_and_no_other_indirect_branch() {
    let t = table();
    for b in e2e_builds() {
        let objs = lower_all(&b);
        for (u, o) in b.units.iter().zip(&objs) {
            for f in &u.fns {
                let what = format!("e2e/{} unit {} @{}", b.name, u.name, f.sym);
                let rows: Vec<_> = o.calls.iter().filter(|c| c.func == f.sym).collect();

                // One calls row per LIR@1 call, with its target set.
                let mut want: Vec<Vec<Symbol>> = lir_calls(f);
                let mut got: Vec<Vec<Symbol>> = rows.iter().map(|c| c.targets.clone()).collect();
                want.sort();
                got.sort();
                assert_eq!(got, want, "{what}: calls rows against LIR@1 calls");

                // Calls rows lie inside a block row of the function.
                let brows = rows_of(o, &f.sym);
                for c in &rows {
                    assert!(
                        brows.iter().any(|r| r.kind == RowKind::Block
                            && r.offset <= c.offset
                            && c.offset < r.offset + r.size),
                        "{what}: calls row {c:?} lies in no block row"
                    );
                }

                // Decode and classify every branch that is not direct.
                let ins = decode_fn(o, &f.sym, t);
                let call_offsets: BTreeSet<u64> = rows.iter().map(|c| c.offset).collect();
                let mut call_instrs = BTreeSet::new();
                for a in &ins {
                    let row = &o.block_map[a.row];
                    match a.instr.row.as_str() {
                        "bl" | "blx_r" => {
                            call_instrs.insert(a.offset);
                            assert!(
                                call_offsets.contains(&a.offset),
                                "{what}: call instruction at {} has no calls row (OB4)",
                                a.offset
                            );
                        }
                        "bx" => {
                            assert_eq!(
                                operand(&a.instr, "rm"),
                                14,
                                "{what}: bx at {} is not bx lr (OB4)",
                                a.offset
                            );
                            assert!(
                                a.last && row.end == Some(BlockEnd::Ret),
                                "{what}: bx at {} is not the return of a ret row (OB4)",
                                a.offset
                            );
                        }
                        "pop" if operand(&a.instr, "pc") != 0 => {
                            assert!(
                                a.last && row.end == Some(BlockEnd::Ret),
                                "{what}: pop of pc at {} is not the return of a ret row (OB4)",
                                a.offset
                            );
                        }
                        "mov_r" => {
                            assert_ne!(
                                operand(&a.instr, "rd"),
                                15,
                                "{what}: mov_r to pc at {} is an indirect branch (OB4)",
                                a.offset
                            );
                        }
                        _ => {}
                    }
                }
                assert_eq!(
                    call_instrs, call_offsets,
                    "{what}: each calls row is at a call instruction"
                );
            }
            let v = validate_obj(o, Some(u), t);
            assert!(
                !v.contains(&ObjRule::OB4),
                "e2e/{} unit {}: validate_obj reports {v:?}",
                b.name,
                u.name
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Row 23 (OB6).

fn json_all(objs: &[Obj]) -> Vec<Vec<u8>> {
    objs.iter().map(obj_to_json).collect()
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Row 23 (29.5.2 OB6: the record is a pure function of the `LIR@1` unit, the backend id and the
/// toolchain build: no time, no host path, no map-iteration order). Over every `e2e` build: two
/// lowerings by two backend values give equal records and equal canonical JSON bytes; lowering in
/// reverse unit order, from units parsed afresh, and on another thread changes no byte; no record
/// holds the corpus path or the crate path. The fields 29.5.2 fixes from the unit (`unit`,
/// `context`, `provenance`) are the unit's.
#[test]
fn obj_is_a_pure_function_of_unit_backend_and_build() {
    let here = env!("CARGO_MANIFEST_DIR");
    let root = corpus::root();
    let root_s = root.display().to_string();
    let paths: Vec<String> = [here.to_owned(), root_s]
        .iter()
        .flat_map(|p| [p.clone(), p.replace('\\', "/"), p.replace('/', "\\")])
        .collect();

    for b in e2e_builds() {
        let a = lower_all(&b);
        let a_json = json_all(&a);
        assert_eq!(
            native_thumb_with(&cortex_m4_rows()).id().as_str(),
            "native(thumbv7em)",
            "the backend id of slice 1 (29.5.2 `arch`)"
        );

        // Same inputs, a second backend value.
        let again = lower_all(&b);
        assert_eq!(a, again, "e2e/{}: two lowerings differ", b.name);
        assert_eq!(
            a_json,
            json_all(&again),
            "e2e/{}: JSON bytes differ",
            b.name
        );

        // Reverse unit order: no state carried from one lower call to the next.
        let vb = verify_all(&b.units, &b.foreign)
            .unwrap_or_else(|r| panic!("e2e/{}: verify_all refused: {r:?}", b.name));
        let be = native_thumb_with(&cortex_m4_rows());
        let mut rev: Vec<Obj> = b
            .units
            .iter()
            .rev()
            .map(|u| be.lower(&vb, u, table()).expect("lower"))
            .collect();
        rev.reverse();
        assert_eq!(
            a_json,
            json_all(&rev),
            "e2e/{}: lowering in reverse unit order changes the records",
            b.name
        );

        // Units parsed afresh (new allocations, so no address can leak into the record).
        let c = corpus::find(CaseKind::E2e, &b.name).expect("case");
        let fresh = Build {
            name: b.name.clone(),
            units: units(&c.path),
            foreign: foreign(&c.path),
        };
        assert_eq!(
            a_json,
            json_all(&lower_all(&fresh)),
            "e2e/{}: units parsed afresh lower to other bytes",
            b.name
        );

        // Another thread.
        let other = std::thread::scope(|s| s.spawn(|| json_all(&lower_all(&b))).join())
            .expect("lowering thread");
        assert_eq!(
            a_json, other,
            "e2e/{}: lowering on another thread changes the records",
            b.name
        );

        for ((u, o), j) in b.units.iter().zip(&a).zip(&a_json) {
            let what = format!("e2e/{} unit {}", b.name, u.name);
            assert_eq!(o.unit, u.name, "{what}: Obj.unit is the unit name");
            assert_eq!(
                o.arch.as_str(),
                "thumbv7em",
                "{what}: native_thumb writes the arch of slice 1 (29.5.2 `arch`)"
            );
            assert_eq!(
                o.context.as_ref(),
                Some(&u.context),
                "{what}: Obj.context is the unit's context"
            );
            assert_eq!(
                o.provenance,
                Provenance::FirstParty,
                "{what}: a backend's record is first_party"
            );
            for p in &paths {
                assert!(
                    !contains(j, p.as_bytes()),
                    "{what}: the record holds the host path {p}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Row 33 (OB7).

/// The `block` rows of one `LIR@1` block, by offset.
fn block_rows<'a>(o: &'a Obj, func: &Symbol, block: u32) -> Vec<&'a BlockRow> {
    let mut v: Vec<&BlockRow> = o
        .block_map
        .iter()
        .filter(|r| &r.func == func && r.kind == RowKind::Block && r.block == Some(block))
        .collect();
    v.sort_by_key(|r| r.offset);
    v
}

/// Row 33 (29.5.2 OB7: a `LIR@1` loop header maps to exactly one `block` row that heads the same
/// loop with the same `bound`; `block_map` carries the bound "as the unit wrote it"). Over every
/// `e2e` unit (the skeleton's `unbounded` idle loop, startup's two `extent` loops): of the header's
/// block rows exactly one carries a bound, it is the row where the block starts (the target of the
/// back edge), and the bound equals the unit's row; no block row carries a bound the unit lacks.
/// Then two lies through the record: the header row's bound changed, and the bound moved to a block
/// that heads no loop; `validate_obj` reports OB7 for each.
#[test]
fn a_loop_header_maps_to_one_block_row_with_its_bound_ob7() {
    let t = table();
    let mut loops = 0usize;
    for b in e2e_builds() {
        let objs = lower_all(&b);
        for (u, o) in b.units.iter().zip(&objs) {
            let what = format!("e2e/{} unit {}", b.name, u.name);
            let wrote: BTreeMap<(Symbol, u32), &BoundKind> = u
                .bounds
                .iter()
                .map(|r| ((r.func.clone(), r.block), &r.bound))
                .collect();

            for ((func, block), bound) in &wrote {
                loops += 1;
                let rows = block_rows(o, func, *block);
                assert!(
                    !rows.is_empty(),
                    "{what}: header @{func} b{block} has no row"
                );
                let with: Vec<_> = rows.iter().filter(|r| r.bound.is_some()).collect();
                assert_eq!(
                    with.len(),
                    1,
                    "{what}: header @{func} b{block} maps to one row with a bound (OB7)"
                );
                assert_eq!(
                    with[0].offset, rows[0].offset,
                    "{what}: the bound of @{func} b{block} is on the row where the block starts"
                );
                assert_eq!(
                    with[0].bound.as_ref(),
                    Some(*bound),
                    "{what}: @{func} b{block} carries the bound as the unit wrote it"
                );
            }
            for r in o.block_map.iter().filter(|r| r.bound.is_some()) {
                let k = r.block.expect("a row with a bound is a block row");
                assert!(
                    wrote.contains_key(&(r.func.clone(), k)),
                    "{what}: row {r:?} carries a bound the unit has no row for (OB7)"
                );
            }
            assert!(
                !validate_obj(o, Some(u), t).contains(&ObjRule::OB7),
                "{what}: validate_obj reports OB7 on the backend's record"
            );

            // Lies through the record.
            let Some(first) = u.bounds.first() else {
                continue;
            };
            let header = block_rows(o, &first.func, first.block)[0].clone();
            let idx = o
                .block_map
                .iter()
                .position(|r| *r == header)
                .expect("header row");

            let mut changed = o.clone();
            changed.block_map[idx].bound = Some(match &first.bound {
                BoundKind::Count(n) => BoundKind::Count(n + 1),
                BoundKind::Unbounded | BoundKind::Extent { .. } => BoundKind::Count(1),
            });
            assert!(
                validate_obj(&changed, Some(u), t).contains(&ObjRule::OB7),
                "{what}: a header row whose bound is not the unit's: OB7"
            );

            // b0 of a function is entered from outside and heads no loop of the corpus' units
            // (every loop header there is a later block).
            let f = u
                .fns
                .iter()
                .find(|f| f.sym == first.func)
                .expect("bound's function");
            assert!(
                !u.bounds.iter().any(|r| r.func == f.sym && r.block == 0),
                "test premise: b0 of @{} heads no loop",
                f.sym
            );
            let entry = block_rows(o, &f.sym, 0)[0].clone();
            let eidx = o
                .block_map
                .iter()
                .position(|r| *r == entry)
                .expect("b0 row");
            let mut moved = o.clone();
            moved.block_map[eidx].bound = moved.block_map[idx].bound.take();
            assert!(
                validate_obj(&moved, Some(u), t).contains(&ObjRule::OB7),
                "{what}: a bound moved off its header to b0: OB7"
            );
        }
    }
    assert!(
        loops >= 3,
        "corpus: the e2e builds hold at least the skeleton's idle loop and startup's two extent loops"
    );
}
