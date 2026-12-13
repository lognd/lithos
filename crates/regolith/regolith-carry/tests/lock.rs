//! `Lock`: parse, print, `lock_hash`, `M00108 lock_conflict_markers`, `M00101 lock_mismatch`.

use regolith_carry::Lock;
use regolith_hash::sha256;

fn h(c: char) -> String {
    c.to_string().repeat(64)
}

fn sample() -> String {
    format!(
        "lithos-lock 1\n\
[locked]\n\
carry cuprite:esc_a.drive_a.fit sha256:{a}\n\
carry cuprite:esc_a@r1.board_netlist sha256:{b}\n\
carry quartzite:blinky.trace.blink_toggles.sim.host.main sha256:{c}\n\
[packages]\n\
lib.ti 0.9 sha256:{d} path=../pkgs/lib.ti\n\
std.materials 2.1 sha256:{e}\n\
verified_against std.tables 1.0 sha256:{f} \"IEC 60364 2019, l.d., 2026-03-01\"\n\
[engines]\n\
feldspar-stats 0.1.0 sha256:{a} platform=x86_64-linux release\n\
verilator 5.024 sha256:{b} platform=aarch64-macos\n\
verilator 5.024 sha256:{c} platform=x86_64-linux release\n\
[store]\n\
remote = file:///srv/lithos-store\n\
[refdes]\n\
cuprite:esc_a@r1 c_bus C1 5f0c2a9e-0000-4000-8000-000000000001\n\
cuprite:esc_a@r1 q[0] Q1 9b1d77e4-0000-4000-8000-000000000002\n\
[computed]\n\
blob sha256:{d} bytes=183004\n\
graph cuprite:esc_a.board_netlist -> quartzite:esc.current.pwm sha256:{e}\n\
ledger_index lab 42 sha256:{f}\n",
        a = h('a'),
        b = h('b'),
        c = h('c'),
        d = h('d'),
        e = h('e'),
        f = h('f')
    )
}

fn codes(text: &str) -> Vec<String> {
    match Lock::parse(text.as_bytes()) {
        Ok(_) => vec![],
        Err(ds) => ds.iter().map(|d| d.code().to_string()).collect(),
    }
}

#[test]
fn the_sample_round_trips() {
    let t = sample();
    let l = Lock::parse(t.as_bytes()).expect("parses");
    assert_eq!(String::from_utf8(l.print()).expect("utf8"), t);
    assert_eq!(Lock::parse(&l.print()).expect("reparse"), l);
    assert_eq!(l.locked.len(), 3);
    assert_eq!(l.engines.len(), 3);
    assert!(l.engines[0].release);
    assert_eq!(
        l.store.as_ref().expect("store").remote,
        "file:///srv/lithos-store"
    );
}

#[test]
fn empty_sections_print_as_headers_alone() {
    let l = Lock::default();
    let t = String::from_utf8(l.print()).expect("utf8");
    assert_eq!(
        t,
        "lithos-lock 1\n[locked]\n[packages]\n[engines]\n[store]\n[refdes]\n[computed]\n"
    );
    assert_eq!(Lock::parse(t.as_bytes()).expect("parses"), l);
}

#[test]
fn lock_hash_covers_locked_through_the_line_before_computed() {
    let t = sample();
    let l = Lock::parse(t.as_bytes()).expect("parses");
    let start = t.find("[locked]\n").expect("locked");
    let end = t.find("[computed]\n").expect("computed");
    assert_eq!(l.lock_hash(), sha256(&t.as_bytes()[start..end]));
    // a computed line moves nothing
    let t2 = t.replace("ledger_index lab 42", "ledger_index lab 43");
    assert_eq!(
        Lock::parse(t2.as_bytes()).expect("parses").lock_hash(),
        l.lock_hash()
    );
    // an authoritative line moves it
    let t3 = t.replace("std.materials 2.1", "std.materials 2.2");
    assert_ne!(
        Lock::parse(t3.as_bytes()).expect("parses").lock_hash(),
        l.lock_hash()
    );
}

#[test]
fn m00108_conflict_markers() {
    let t = sample().replace(
        "ledger_index lab 42 sha256:",
        "<<<<<<< ours\nledger_index lab 42 sha256:",
    );
    let t = t.replacen(
        &format!("{}\n", h('f')),
        &format!(
            "{}\n=======\nledger_index lab 43 sha256:{}\n>>>>>>> theirs\n",
            h('f'),
            h('f')
        ),
        1,
    );
    let cs = codes(&t);
    assert!(!cs.is_empty());
    assert!(cs.iter().all(|c| c == "M00108"), "{cs:?}");
}

#[test]
fn m00101_malformed_lines() {
    let t = sample();
    // unsorted section
    let unsorted = t.replace(
        &format!("carry cuprite:esc_a.drive_a.fit sha256:{a}\ncarry cuprite:esc_a@r1.board_netlist sha256:{b}\n", a = h('a'), b = h('b')),
        &format!("carry cuprite:esc_a@r1.board_netlist sha256:{b}\ncarry cuprite:esc_a.drive_a.fit sha256:{a}\n", a = h('a'), b = h('b')),
    );
    assert_eq!(codes(&unsorted), vec!["M00101"]);
    // a `#` key in a locked carry id
    let hashkey = t.replace("drive_a.fit", "drive_a#fit=2");
    assert_eq!(codes(&hashkey), vec!["M00101"]);
    // a short hash
    assert_eq!(
        codes(&t.replace(
            &format!("lib.ti 0.9 sha256:{}", h('d')),
            "lib.ti 0.9 sha256:dd"
        )),
        vec!["M00101"]
    );
    // another format version
    assert_eq!(
        codes(&t.replace("lithos-lock 1", "lithos-lock 2")),
        vec!["M00101"]
    );
    // a missing section header
    assert_eq!(codes(&t.replace("[refdes]\n", "")), vec!["M00101"]);
    // CRLF
    assert_eq!(codes(&t.replace('\n', "\r\n")), vec!["M00101"]);
}
