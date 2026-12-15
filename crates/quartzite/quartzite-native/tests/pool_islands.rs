//! A function whose constants outrun one `ldr_pc` reach (1020 bytes) lowers with literal pool
//! islands inside the body (29.5.2 row kinds: one block may have several rows; a `pool` row is
//! never decoded and never a branch target), not one pool at the end.

use std::fmt::Write;

use quartzite_lir::{LirUnit, parse_unit, verify_all};
use quartzite_mc::thumb;
use quartzite_native::{Backend, native_thumb};
use quartzite_obj::{BlockEnd, Obj, RowKind, SectionContents, validate_obj};

/// `fn @f`, one block, `n` xors of distinct constants above 255 and every ninth an `addr` word.
fn long_body(n: u32) -> String {
    let mut s = String::from("lir 1\nunit app context main\nspace mem bits 32\n");
    s.push_str("data @tbl mem rodata default align 4 = 78563412\n");
    s.push_str("fn @f(v0: i32) -> i32 {\nb0():\n");
    let mut acc = 0;
    let mut next = 1;
    for k in 0..n {
        if k % 9 == 8 {
            writeln!(s, "    v{next}: i32 = addr @tbl").expect("a write to a String");
        } else {
            writeln!(s, "    v{next}: i32 = iconst {}", 0x1234_5600 + 7 * k)
                .expect("a write to a String");
        }
        writeln!(s, "    v{}: i32 = xor v{acc}, v{next}", next + 1).expect("a write to a String");
        acc = next + 1;
        next += 2;
    }
    writeln!(s, "    ret v{acc}\n}}").expect("a write to a String");
    for l in 0..=2 * n {
        writeln!(s, "span @f b0.{l} app.qz:1:{}", l + 1).expect("a write to a String");
    }
    s
}

fn lower(n: u32) -> (LirUnit, Obj) {
    let u = parse_unit(long_body(n).as_bytes()).expect("parse");
    let vb = verify_all(std::slice::from_ref(&u), &[]).expect("verify");
    let o = native_thumb()
        .lower(&vb, &u, thumb())
        .unwrap_or_else(|d| panic!("a long body lowers: {d:?}"));
    (u, o)
}

#[test]
fn a_body_past_one_ldr_reach_lowers_with_pool_islands() {
    let (u, o) = lower(300);
    let pools: Vec<_> = o
        .block_map
        .iter()
        .filter(|r| r.kind == RowKind::Pool)
        .collect();
    assert!(pools.len() > 1, "islands inside the body: {}", pools.len());
    assert!(pools.iter().all(|p| p.offset % 4 == 0 && p.size % 4 == 0));
    assert_eq!(validate_obj(&o, Some(&u), thumb()), []);
}

#[test]
fn an_island_is_jumped_over_by_a_branch_row_of_the_same_block() {
    let (_, o) = lower(300);
    let rows = &o.block_map;
    let mut islands = 0;
    for (k, r) in rows.iter().enumerate() {
        if r.kind != RowKind::Pool || k + 1 == rows.len() {
            continue;
        }
        // Before the island: a row that ends in `b` (maybe a pad row between); after it, code.
        let before = rows[..k]
            .iter()
            .rev()
            .find(|x| x.kind == RowKind::Block)
            .expect("code before the pool");
        assert_eq!(before.end, Some(BlockEnd::Branch));
        assert_eq!(rows[k + 1].kind, RowKind::Block);
        assert_eq!(rows[k + 1].block, before.block);
        islands += 1;
    }
    assert!(islands > 0);
}

#[test]
fn every_address_word_relocation_lies_in_a_pool_row() {
    let (_, o) = lower(300);
    assert!(o.relocs.iter().any(|r| r.kind.as_str() == "abs32"));
    for rel in o.relocs.iter().filter(|r| r.kind.as_str() == "abs32") {
        let in_pool = o.block_map.iter().any(|r| {
            r.kind == RowKind::Pool && rel.offset >= r.offset && rel.offset < r.offset + r.size
        });
        assert!(in_pool, "{rel:?}");
    }
    assert!(matches!(o.sections[0].contents, SectionContents::Bytes(_)));
}

#[test]
fn a_short_body_keeps_its_one_pool_at_the_end() {
    let (_, o) = lower(20);
    let pools = o
        .block_map
        .iter()
        .filter(|r| r.kind == RowKind::Pool)
        .count();
    assert_eq!(pools, 1);
    let last = o.block_map.last().expect("rows");
    assert_eq!(last.kind, RowKind::Pool);
}
