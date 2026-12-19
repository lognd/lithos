//! `lithos-cli::process_entry` (ticket LC2): the process entry points `run_os`, `not_unicode`
//! and `emit` (lithos 10.1, N14-L427: an output the host will not take is class 2).

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

use lithos_cli::{Rendered, emit, not_unicode, run_os};

/// A writer the host refuses.
struct Refuse;

impl Write for Refuse {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed"))
    }
}

fn rendered(exit: i32) -> Rendered {
    Rendered {
        stdout: b"out\n".to_vec(),
        stderr: b"err\n".to_vec(),
        exit,
    }
}

#[cfg(windows)]
fn invalid_unit() -> OsString {
    std::os::windows::ffi::OsStringExt::from_wide(&[0x61, 0xD800])
}

#[cfg(unix)]
fn invalid_unit() -> OsString {
    std::os::unix::ffi::OsStringExt::from_vec(vec![0x61, 0xFF])
}

#[test]
fn not_unicode_is_m00104_argument_unresolved_at_class_1() {
    let r = not_unicode("a\u{fffd}");
    assert_eq!(r.exit, 1);
    let out = String::from_utf8(r.stdout).unwrap();
    assert!(out.contains("M00104"), "{out}");
    assert!(out.contains("a\u{fffd}"), "{out}");
}

#[test]
fn a_non_unicode_argument_is_not_unicode_text() {
    let r = run_os([invalid_unit()], Path::new("."));
    assert_eq!(r.exit, 1);
    assert!(String::from_utf8(r.stdout).unwrap().contains("M00104"));
}

#[test]
fn unicode_arguments_run_the_command_line() {
    let r = run_os([OsString::from("--version")], Path::new("."));
    assert_eq!(r.exit, 0);
    assert!(!r.stdout.is_empty());
}

#[test]
fn an_accepted_output_keeps_the_run_class() {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(emit(&rendered(1), &mut out, &mut err), 1);
    assert_eq!(out, b"out\n");
    assert_eq!(err, b"err\n");
}

#[test]
fn a_refused_stdout_is_class_2_and_named_on_stderr() {
    let mut err = Vec::new();
    assert_eq!(emit(&rendered(0), &mut Refuse, &mut err), 2);
    let text = String::from_utf8(err).unwrap();
    assert!(text.contains("lithos: io: <stdout>: closed"), "{text}");
}

#[test]
fn a_refused_stderr_is_class_2() {
    let mut out = Vec::new();
    assert_eq!(emit(&rendered(0), &mut out, &mut Refuse), 2);
}

#[test]
fn a_refused_output_never_lowers_a_higher_class() {
    assert_eq!(emit(&rendered(3), &mut Refuse, &mut Refuse), 3);
}
