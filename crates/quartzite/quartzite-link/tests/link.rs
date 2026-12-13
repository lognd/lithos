//! Linker tests, rows 13 to 18 of `docs/notes/test_plan_v0.md` (step A3; quartzite 29.5.2 Linker LK2
//! to LK8, 29.5.3 AN1, 29.5.7 Record encoding, Region table, `link/<name>/` case form).
//!
//! Corpus: `conformance/quartzite/_toolchain/link/<name>/` (`objs/*.obj.json`, `regions.toml`,
//! `expect.toml`), read through `quartzite-corpus`. The objects are hand-written canonical `Obj@1`
//! JSON; their code bytes are Thumb words of `mc/thumb/vectors.tsv` (`bl imm24=0`, `b imm11=-2`,
//! `bx rm=14`, `nop`; the linker does not execute them).
//!
//! | case | what it pins |
//! | --- | --- |
//! | `lk2_unreached` | `code.unused` is reached by no root (LK2); `tick` is reached by a `bl` relocation |
//! | `lk4_order_ab`, `lk4_order_ba` | the same two objects in two unit orders (LK4): `vectors` first whatever the unit order, then code by unit then declaration order (`zeta` before `alpha`), then `rodata`, then the `data` load image; RAM `data` then `bss`; extents (LK8) |
//! | `lk3_capacity` | the same objects into a 16-byte flash: `Q88003 region_capacity_exceeded` (LK3) |
//!
//! What the cases rest on (decisions N14-Q236, N14-Q237, N14-Q238):
//! - Relocation kinds of the Thumb table are `abs32` (the absolute kind) and `bl` (29.5.7);
//!   [`reloc_kinds_of_the_corpus_are_rows_of_the_table`] holds the corpus to the table.
//! - `block_map` offsets count from the function's section and `block` is the decimal block number
//!   (29.5.2 Offsets); a relocated field is zero in `bytes`.
//! - `[symbols]` of `expect.toml` compares the link's address map, whose function values are the
//!   `fn_addr` values (Thumb: bit 0 set, 29.5.1 Data); `functions[].addr` of the annotation is the
//!   byte address (29.5.3).
//! - An extent the file does not list is, if the link reports it, empty (`lo == hi`, LK8).
//! - The ELF is checked here for its identification bytes (29.5.7 Image form: ELF32, little-endian)
//!   and its sha256 against `Annotation.image`; `verify_image` and the emulator read it in `qz` row 20.

use std::collections::BTreeSet;
use std::path::Path;

use quartzite_corpus::{
    Case, CaseKind, ExtentHex, cases, find, hex_u64, read_link_expect, read_objs, read_regions,
};
use quartzite_link::{LinkInput, Linked, Region, RegionTable, import_elf, link};
use quartzite_lir::{Extent, SectionKind, Symbol};
use quartzite_mc::thumb;
use quartzite_obj::{Obj, annotation_from_json, annotation_to_json, obj_from_json, obj_to_json};
use regolith_diag::{Diagnostic, Registry};

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn hex(s: &str) -> u64 {
    hex_u64(s).unwrap_or_else(|e| panic!("corpus: {e}"))
}

fn case(name: &str) -> Case {
    find(CaseKind::Link, name).unwrap_or_else(|| panic!("corpus: link/{name} is missing"))
}

/// `regions.toml` as the linker's input.
fn region_table(dir: &Path) -> (RegionTable, Vec<String>) {
    let r = read_regions(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    let table = RegionTable {
        arch: sym(&r.arch),
        regions: r
            .regions
            .iter()
            .map(|g| Region {
                name: sym(&g.name),
                space: sym(&g.space),
                lo: hex(&g.lo),
                hi: hex(&g.hi),
                caps: g.caps.iter().map(|c| sym(c)).collect(),
            })
            .collect(),
        place: r.place.iter().map(|(k, v)| (sym(k), sym(v))).collect(),
        stack_region: sym(&r.stack_region),
        stack_size: hex(&r.stack_size),
        stack_top: None,
    };
    (table, r.unit_order)
}

/// The objects of a case in the `unit_order` of its `regions.toml` (LK4: unit order is an input).
fn objs_in_unit_order(dir: &Path, unit_order: &[String]) -> Vec<Obj> {
    let raw = read_objs(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    let mut objs: Vec<Obj> = raw
        .iter()
        .map(|(stem, bytes)| {
            let o = obj_from_json(bytes)
                .unwrap_or_else(|e| panic!("{}: objs/{stem}.obj.json: {e}", dir.display()));
            assert_eq!(
                o.unit.as_str(),
                stem,
                "objs/{stem}.obj.json: file stem is the unit"
            );
            o
        })
        .collect();
    assert_eq!(
        objs.len(),
        unit_order.len(),
        "{}: one object per unit",
        dir.display()
    );
    objs.sort_by_key(|o| {
        unit_order
            .iter()
            .position(|u| u == o.unit.as_str())
            .unwrap_or_else(|| panic!("unit {} is in no unit_order", o.unit))
    });
    objs
}

fn run(name: &str) -> (Vec<Obj>, Result<Linked, Vec<Diagnostic>>) {
    let c = case(name);
    let (regions, order) = region_table(&c.path);
    let objs = objs_in_unit_order(&c.path, &order);
    let t = thumb();
    let out = link(&LinkInput {
        objs: &objs,
        regions: &regions,
        table: t,
    });
    (objs, out)
}

fn linked(name: &str) -> (Vec<Obj>, Linked) {
    let (objs, out) = run(name);
    let l = out.unwrap_or_else(|d| panic!("link/{name}: link refused: {d:?}"));
    (objs, l)
}

fn region_kind(key: &str) -> (Symbol, SectionKind) {
    let (region, kind) = key
        .rsplit_once('.')
        .unwrap_or_else(|| panic!("corpus: extent key `{key}` is not <region>.<kind>"));
    let k = match kind {
        "data" => SectionKind::Data,
        "bss" => SectionKind::Bss,
        "noinit" => SectionKind::Noinit,
        other => panic!("corpus: extent key `{key}`: kind `{other}` has no LK8 extent"),
    };
    (sym(region), k)
}

fn want_extent(e: &ExtentHex) -> Extent {
    Extent {
        lo: hex(&e.lo),
        hi: hex(&e.hi),
        load: e.load.as_deref().map(hex),
    }
}

/// The names of the symbols defined in a section of the objects.
fn symbols_of_section<'a>(objs: &'a [Obj], section: &str) -> Vec<&'a Symbol> {
    objs.iter()
        .flat_map(|o| o.symbols.iter())
        .filter(|s| s.section.as_str() == section)
        .map(|s| &s.name)
        .collect()
}

/// `[symbols]`, `[extents]` and `not_placed` of `expect.toml` against a successful link.
fn check_expect(name: &str, objs: &[Obj], l: &Linked) {
    let c = case(name);
    let e = read_link_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    assert!(
        e.diagnostic.is_none(),
        "link/{name}: expects a diagnostic, not a result"
    );
    for (s, a) in &e.symbols {
        assert_eq!(
            l.map.symbols.get(&sym(s)).map(|v| format!("{v:#010x}")),
            Some(format!("{:#010x}", hex(a))),
            "link/{name}: address value of `{s}`"
        );
    }
    let listed: BTreeSet<(Symbol, SectionKind)> =
        e.extents.keys().map(|k| region_kind(k)).collect();
    for (k, x) in &e.extents {
        assert_eq!(
            l.map.extents.get(&region_kind(k)),
            Some(&want_extent(x)),
            "link/{name}: extent {k} (LK8)"
        );
    }
    for (k, x) in &l.map.extents {
        if !listed.contains(k) {
            assert_eq!(
                x.lo, x.hi,
                "link/{name}: extent {k:?} holds no section, so lo == hi (LK8)"
            );
        }
    }
    for s in &e.not_placed {
        let names = symbols_of_section(objs, s);
        assert!(
            !names.is_empty(),
            "corpus: link/{name}: section {s} defines no symbol"
        );
        for n in names {
            assert!(
                !l.map.symbols.contains_key(n),
                "link/{name}: `{n}` of unreached section {s} has an address (LK2)"
            );
            assert!(
                !l.annotation.functions.iter().any(|f| &f.symbol == n),
                "link/{name}: `{n}` of unreached section {s} is in the annotation (LK2)"
            );
        }
    }
}

/// The relocation kinds the hand-written objects use are kinds of the Thumb table (OB5), and the
/// table names exactly `abs32` and `bl` in slice 1 (29.5.7, decision N14-Q237).
#[test]
fn reloc_kinds_of_the_corpus_are_rows_of_the_table() {
    let t = thumb();
    let kinds: BTreeSet<&str> = t.reloc_kinds().iter().map(Symbol::as_str).collect();
    assert_eq!(
        kinds,
        BTreeSet::from(["abs32", "bl"]),
        "29.5.7: relocation kinds of the Thumb table in slice 1"
    );
    for c in cases(CaseKind::Link) {
        for (stem, bytes) in read_objs(&c.path).unwrap_or_else(|e| panic!("corpus: {e}")) {
            let o = obj_from_json(&bytes).unwrap_or_else(|e| panic!("link/{}/{stem}: {e}", c.name));
            for r in &o.relocs {
                assert!(
                    t.reloc_kinds().contains(&r.kind),
                    "link/{}/{stem} uses relocation kind `{}`, which the Thumb table does \
                     not name (29.5.7)",
                    c.name,
                    r.kind
                );
            }
        }
    }
}

/// The hand-written objects are canonical `Obj@1` JSON (29.5.7): reading then writing gives the bytes.
#[test]
fn the_corpus_objects_are_canonical_records() {
    let all = cases(CaseKind::Link);
    assert!(all.len() >= 4, "corpus: the link cases of step A3");
    for c in all {
        for (stem, bytes) in read_objs(&c.path).unwrap_or_else(|e| panic!("corpus: {e}")) {
            let o = obj_from_json(&bytes).unwrap_or_else(|e| panic!("link/{}/{stem}: {e}", c.name));
            assert_eq!(
                String::from_utf8_lossy(&obj_to_json(&o)),
                String::from_utf8_lossy(&bytes),
                "link/{}/{stem}: obj_to_json(obj_from_json(b)) == b",
                c.name
            );
        }
    }
}

/// Row 13 (LK2): a section no root reaches is not placed; one reached through a relocation is.
#[test]
fn unreached_section_is_not_placed() {
    let (objs, l) = linked("lk2_unreached");
    check_expect("lk2_unreached", &objs, &l);
    assert!(
        l.map.symbols.contains_key(&sym("tick")),
        "LK2: `tick` is reached by `bl` from a root"
    );
    // Every case that names a `not_placed` section.
    for c in cases(CaseKind::Link) {
        let e = read_link_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        if e.diagnostic.is_none() && !e.not_placed.is_empty() {
            let (objs, l) = linked(&c.name);
            check_expect(&c.name, &objs, &l);
        }
    }
}

/// Row 14 (LK3, LK4): layout is section kind, then unit order, then declaration order, never a name;
/// the same objects in two unit orders give the two layouts of the corpus; a region too small is the
/// one diagnostic `Q88003 region_capacity_exceeded`.
#[test]
fn layout_follows_kind_then_unit_then_declaration_order_never_a_name() {
    for name in ["lk4_order_ab", "lk4_order_ba"] {
        let (objs, l) = linked(name);
        check_expect(name, &objs, &l);
        let a = |s: &str| l.map.symbols[&sym(s)];
        // Kind order inside flash: vectors < code < rodata.
        assert!(
            a("vectors") < a("zeta") && a("vectors") < a("reset"),
            "{name}: vectors first (LK4)"
        );
        assert!(
            a("zeta") < a("table") && a("reset") < a("table"),
            "{name}: code before rodata (LK4)"
        );
        // Declaration order, against name order.
        assert!(
            a("zeta") < a("alpha"),
            "{name}: `zeta` is declared before `alpha` (LK4, never a name)"
        );
        // RAM: data before bss.
        assert!(a("counter") < a("buf"), "{name}: data before bss (LK4)");
    }
    let (_, ab) = linked("lk4_order_ab");
    let (_, ba) = linked("lk4_order_ba");
    let s = |l: &Linked, n: &str| l.map.symbols[&sym(n)];
    assert!(
        s(&ab, "zeta") < s(&ab, "reset"),
        "unit order a, b: a's code first"
    );
    assert!(
        s(&ba, "reset") < s(&ba, "zeta"),
        "unit order b, a: b's code first"
    );
    assert_ne!(
        ab.image.elf, ba.image.elf,
        "the unit order is an input of the link"
    );

    // LK3: capacity.
    let c = case("lk3_capacity");
    let e = read_link_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let (code, slug) = e.diagnostic.expect("lk3_capacity expects a diagnostic");
    let (_, out) = run("lk3_capacity");
    let Err(diags) = out else {
        panic!("link/lk3_capacity: linked into a 16-byte flash; want {code} {slug}")
    };
    assert_eq!(
        diags.len(),
        1,
        "link/lk3_capacity: one diagnostic, got {diags:?}"
    );
    let got = diags[0].code();
    assert_eq!(got.to_string(), code, "link/lk3_capacity: code");
    let row = Registry::builtin()
        .get(got)
        .unwrap_or_else(|| panic!("{got} is not in CODES.md"));
    assert_eq!(row.slug(), slug, "link/lk3_capacity: slug");
}

/// Row 15 (LK8): the linker-defined extents bound the sections of their kind, are padded to the Thumb
/// `extent_align` of 4, the `data` extent carries its load address after `rodata` in flash, and the
/// stack extent is the top `[stack] size` bytes of its region.
#[test]
fn linker_defined_symbols_bound_each_extent_lk8() {
    let name = "lk4_order_ab";
    let (objs, l) = linked(name);
    check_expect(name, &objs, &l);
    let c = case(name);
    let (regions, _) = region_table(&c.path);
    let sram = regions
        .regions
        .iter()
        .find(|r| r.name == regions.stack_region)
        .expect("stack region");
    assert_eq!(
        l.map.stack,
        Extent {
            lo: sram.hi - regions.stack_size,
            hi: sram.hi,
            load: None,
        },
        "LK8: __lk.stack.lo/.hi from runtime {{ stack: }}"
    );
    for ((region, kind), x) in &l.map.extents {
        assert!(x.lo <= x.hi, "extent {region}.{kind:?}: lo <= hi");
        assert_eq!(
            x.lo % 4,
            0,
            "extent {region}.{kind:?}: lo padded to extent_align 4"
        );
        assert_eq!(
            x.hi % 4,
            0,
            "extent {region}.{kind:?}: hi padded to extent_align 4"
        );
        if *kind != SectionKind::Data {
            assert_eq!(
                x.load, None,
                "extent {region}.{kind:?}: `load` is for data only"
            );
        }
    }
    let data = l.map.extents[&(sym("sram"), SectionKind::Data)];
    let bss = l.map.extents[&(sym("sram"), SectionKind::Bss)];
    let at = |s: &str| l.map.symbols[&sym(s)];
    assert!(
        data.lo <= at("counter") && at("counter") + 4 <= data.hi,
        "counter inside sram.data"
    );
    assert!(
        bss.lo <= at("buf") && at("buf") + 16 <= bss.hi,
        "buf inside sram.bss"
    );
    let load = data.load.expect("sram.data has a load address");
    assert!(
        load >= at("table") + 4,
        "LK4: the data load image follows rodata"
    );
    // The linker-defined names occupy no byte: none is a function of the annotation.
    for f in &l.annotation.functions {
        assert!(
            !f.symbol.as_str().starts_with("__lk."),
            "LK8: {} occupies no byte",
            f.symbol
        );
    }
}

/// Row 16 (LK6, ELF): the link writes an ELF image and an annotation whose `image` is the image's
/// sha256; the annotation lists the placed functions in ascending `addr` and round-trips its JSON.
#[test]
fn the_elf_image_and_the_annotation_are_written() {
    let (objs, l) = linked("lk4_order_ab");
    let elf = &l.image.elf;
    assert!(elf.len() > 52, "an ELF32 image has at least its header");
    assert_eq!(&elf[..4], b"\x7fELF", "ELF magic");
    assert_eq!(elf[4], 1, "ELFCLASS32");
    assert_eq!(elf[5], 1, "ELFDATA2LSB (little-endian)");
    assert_eq!(
        l.annotation.image,
        regolith_hash::sha256(elf),
        "Annotation.image is sha256 of the ELF"
    );
    let fns: BTreeSet<&str> = l
        .annotation
        .functions
        .iter()
        .map(|f| f.symbol.as_str())
        .collect();
    let want: BTreeSet<&str> = objs
        .iter()
        .flat_map(|o| o.symbols.iter())
        .filter(|s| s.kind == quartzite_obj::SymKind::Fn)
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(fns, want, "annotation functions[] are the placed functions");
    let addrs: Vec<u64> = l.annotation.functions.iter().map(|f| f.addr).collect();
    assert!(
        addrs.windows(2).all(|w| w[0] < w[1]),
        "functions[] in ascending addr"
    );
    for f in &l.annotation.functions {
        assert_eq!(
            l.map.symbols.get(&f.symbol),
            Some(&(f.addr | 1)),
            "functions[].addr of {} is the byte address; the map holds the fn_addr value (29.5.3)",
            f.symbol
        );
    }
    let baddrs: Vec<u64> = l.annotation.blocks.iter().map(|b| b.addr).collect();
    assert!(!baddrs.is_empty(), "blocks[] carries the block_map rows");
    assert!(
        baddrs.windows(2).all(|w| w[0] <= w[1]),
        "blocks[] in ascending addr"
    );
    let j = annotation_to_json(&l.annotation);
    let back = annotation_from_json(&j).expect("annotation JSON reads back");
    assert_eq!(back, l.annotation, "annotation JSON round trip");
    let v: serde_json::Value = serde_json::from_slice(&j).expect("annotation is JSON");
    assert_eq!(v["record"], "Annotation");
    assert_eq!(v["v"], "1");
    assert_eq!(
        v["image"],
        regolith_hash::sha256(elf).to_hex(),
        "image as lower-case hex"
    );
}

/// Row 17 (LK7): equal inputs give equal image, annotation and address-map bytes, on one host.
#[test]
fn equal_inputs_give_equal_image_bytes() {
    for c in cases(CaseKind::Link) {
        let e = read_link_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        if e.diagnostic.is_some() {
            continue;
        }
        let (_, one) = linked(&c.name);
        let (_, two) = linked(&c.name);
        assert_eq!(one.image, two.image, "link/{}: image bytes", c.name);
        assert_eq!(
            annotation_to_json(&one.annotation),
            annotation_to_json(&two.annotation),
            "link/{}: annotation bytes",
            c.name
        );
        assert_eq!(one.map, two.map, "link/{}: address map", c.name);
        assert_eq!(one.veneers, two.veneers, "link/{}: veneers", c.name);
    }
}

/// The annotation keys of 29.5.3 and 29.5.7 (`v`, `record`, the field names of the tables).
const ANNOTATION_KEYS: &[&str] = &[
    "v",
    "record",
    "image",
    "functions",
    "symbol",
    "addr",
    "size",
    "frame_bytes",
    "context",
    "provenance",
    "blocks",
    "fn",
    "kind",
    "end",
    "bound",
    "calls",
    "targets",
    "windows",
    "id",
    "addr_lo",
    "addr_hi",
    "contracts",
    "row",
    "lines",
    "span",
];

fn walk(v: &serde_json::Value, keys: &mut BTreeSet<String>, strings: &mut Vec<String>) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, x) in m {
                keys.insert(k.clone());
                walk(x, keys, strings);
            }
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, keys, strings)),
        serde_json::Value::String(s) => strings.push(s.clone()),
        other => {
            panic!("29.5.7: the annotation holds objects, arrays and strings only, not {other}")
        }
    }
}

/// Row 18 (AN1): the annotation names no backend: its keys are those of 29.5.3 only, and no value
/// spells a backend id (`native(..)`, `cc(..)`).
#[test]
fn annotation_names_no_backend() {
    for c in cases(CaseKind::Link) {
        let e = read_link_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        if e.diagnostic.is_some() {
            continue;
        }
        let (_, l) = linked(&c.name);
        let j = annotation_to_json(&l.annotation);
        let v: serde_json::Value = serde_json::from_slice(&j).expect("annotation is JSON");
        let mut keys = BTreeSet::new();
        let mut strings = Vec::new();
        walk(&v, &mut keys, &mut strings);
        let allowed: BTreeSet<String> = ANNOTATION_KEYS.iter().map(|s| (*s).to_owned()).collect();
        let extra: Vec<&String> = keys.difference(&allowed).collect();
        assert!(
            extra.is_empty(),
            "link/{}: AN1: keys outside 29.5.3: {extra:?}",
            c.name
        );
        for s in &strings {
            assert!(
                !s.starts_with("native") && !s.starts_with("cc(") && !s.contains("backend"),
                "link/{}: AN1: the annotation spells a backend: `{s}`",
                c.name
            );
        }
    }
}

/// Foreign import is cut from slice 1 (test plan section 6): every input, an ELF header included, is
/// refused as `Q84423 extern_relocation_unsupported` naming the block, never imported by a guess.
#[test]
fn foreign_import_is_refused_in_slice_1() {
    let block = Symbol::new("ext");
    let elf_header = [0x7f, b'E', b'L', b'F', 1, 1, 1, 0];
    for bytes in [&b""[..], &elf_header[..]] {
        let d = import_elf(bytes, &block).expect_err("slice 1 imports nothing");
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0].code().to_string(), "Q84423");
        let row = Registry::builtin().get(d[0].code()).expect("in CODES.md");
        assert_eq!(row.slug(), "extern_relocation_unsupported");
    }
}

/// A fixed stack (`RegionTable.stack_top`, decision N14-Q260; `runtime { stack: <region>[lo..hi] }`
/// of 20.4): the stack is its stated range, not the region's top; the run kinds of its region go
/// below it, or, when they do not fit there, above it whole; a range that leaves the region, or run
/// kinds that fit neither side, are `Q88003 region_capacity_exceeded`. The objects of `lk4_order_ab`
/// hold 0x14 bytes of RAM (`sram.data` 4, `sram.bss` 0x10).
#[test]
fn a_fixed_stack_keeps_its_range_and_ram_on_both_sides_stays_usable() {
    let c = case("lk4_order_ab");
    let (regions, order) = region_table(&c.path);
    let objs = objs_in_unit_order(&c.path, &order);
    let with_top = |top: u64, size: u64| {
        let mut r = regions.clone();
        r.stack_top = Some(top);
        r.stack_size = size;
        link(&LinkInput {
            objs: &objs,
            regions: &r,
            table: thumb(),
        })
    };
    let at = |l: &Linked, s: &str| l.map.symbols[&sym(s)];

    // Room below: RAM from the region's lo, the stack where stated, RAM above it unused but offered.
    let l = with_top(0x2000_0800, 0x400).expect("links");
    assert_eq!((l.map.stack.lo, l.map.stack.hi), (0x2000_0400, 0x2000_0800));
    assert_eq!(at(&l, "counter"), 0x2000_0000);
    assert_eq!(at(&l, "buf"), 0x2000_0004);

    // 0x10 bytes below the stack, 0x14 needed: the run kinds go above it.
    let l = with_top(0x2000_0410, 0x400).expect("links");
    assert_eq!((l.map.stack.lo, l.map.stack.hi), (0x2000_0010, 0x2000_0410));
    assert_eq!(at(&l, "counter"), 0x2000_0410);
    assert_eq!(at(&l, "buf"), 0x2000_0414);
    let bss = l.map.extents[&(sym("sram"), SectionKind::Bss)];
    assert_eq!((bss.lo, bss.hi), (0x2000_0414, 0x2000_0424));

    // A stack past the region's hi, and a stack that leaves room on neither side.
    for (top, size) in [(0x2002_0010, 0x400), (0x2002_0000 - 0x10, 0x2_0000 - 0x20)] {
        let ds = with_top(top, size).expect_err("refused");
        assert_eq!(
            ds.iter().map(|d| d.code().to_string()).collect::<Vec<_>>(),
            ["Q88003"],
            "stack_top {top:#x} size {size:#x}"
        );
    }
}
