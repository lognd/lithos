//! A frame holds the values that live across blocks and the few block-local values alive at once,
//! not one slot per value: a body of hundreds of values lowers, and a frame past one `sub sp`
//! (508 bytes) takes more than one.

use std::fmt::Write;

use quartzite_lir::{parse_unit, verify_all};
use quartzite_mc::thumb;
use quartzite_native::{Backend, BackendDefect, native_thumb};

/// `fn @f` of `keep` values made in `b0`, `n` chained adds there, and a jump to `b1`, which sums
/// the `keep` values: they are read outside the block that makes them.
fn chain(n: usize, keep: usize) -> String {
    let mut s = String::from("lir 1\nunit app context main\nspace mem bits 32\n");
    s.push_str("fn @f(v0: i32, v1: i32) -> i32 {\nb0():\n");
    let mut next = 2;
    for _ in 0..keep {
        writeln!(s, "    v{next}: i32 = add.wrap v0, v1").expect("a write to a String");
        next += 1;
    }
    let mut acc = 0;
    for _ in 0..n {
        writeln!(s, "    v{next}: i32 = add.wrap v{acc}, v1").expect("a write to a String");
        acc = next;
        next += 1;
    }
    s.push_str("    jump b1()\nb1():\n");
    let mut sum = acc;
    for k in 2..2 + keep {
        writeln!(s, "    v{next}: i32 = add.wrap v{sum}, v{k}").expect("a write to a String");
        sum = next;
        next += 1;
    }
    writeln!(s, "    ret v{sum}\n}}").expect("a write to a String");
    // One span row for each line of each block (LV7).
    for (b, lines) in [(0, keep + n + 1), (1, keep + 1)] {
        for l in 0..lines {
            writeln!(s, "span @f b{b}.{l} app.qz:1:{}", l + 1).expect("a write to a String");
        }
    }
    s
}

/// The largest frame of the lowered unit, in bytes.
fn frame(text: &str) -> Result<u64, BackendDefect> {
    let u = parse_unit(text.as_bytes()).expect("parse");
    let vb = verify_all(std::slice::from_ref(&u), &[]).expect("verify");
    native_thumb()
        .lower(&vb, &u, thumb())
        .map(|o| o.frames.iter().map(|f| f.bytes).max().unwrap_or(0))
}

#[test]
fn a_body_of_hundreds_of_values_lowers_in_a_small_frame() {
    let bytes = frame(&chain(400, 0)).expect("the body lowers");
    assert!(bytes < 128, "block-local values share slots: {bytes}");
}

#[test]
fn values_read_in_another_block_keep_a_slot_and_a_big_frame_takes_several_sub_sp() {
    let bytes = frame(&chain(10, 130)).expect("the body lowers");
    assert!(bytes > 508, "{bytes}");
}

#[test]
fn too_many_values_alive_at_once_is_refused_not_miscompiled() {
    assert!(matches!(
        frame(&chain(10, 300)),
        Err(BackendDefect::Unsupported(_))
    ));
}
