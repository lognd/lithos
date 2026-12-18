//! `lithos-cli::exit_classes` (ticket LC2): exit classes, the panic guard, the real binary.
//!
//! Spec: lithos 10.1 Exit codes and machine output (classes 2 to 5 from `lithos-protocol`, one
//! table), Outcomes without a code (N14-L423 tool defect line and note), 14.3 T19a.

use std::process::Command;

use lithos_cli::guard;

fn lithos() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lithos"))
}

#[test]
fn a_panic_is_one_tool_defect_line_and_class_3() {
    let r = guard(|| panic!("boom"));
    assert_eq!(r.exit, 3);
    let err = String::from_utf8(r.stderr).unwrap();
    assert_eq!(
        err,
        "lithos: tool defect: internal failure: boom\n  = note: a defect or a limit of this toolchain, not an error in the workspace\n"
    );
    assert!(r.stdout.is_empty());
}

#[test]
fn a_string_panic_payload_is_named_too() {
    let r = guard(|| panic!("{}", String::from("formatted")));
    assert!(
        String::from_utf8(r.stderr)
            .unwrap()
            .contains("internal failure: formatted")
    );
    assert_eq!(r.exit, 3);
}

#[test]
fn a_clean_closure_is_passed_through() {
    let r = guard(|| lithos_cli::Rendered {
        stdout: b"ok\n".to_vec(),
        stderr: Vec::new(),
        exit: 0,
    });
    assert_eq!((r.exit, r.stdout), (0, b"ok\n".to_vec()));
}

#[test]
fn the_binary_exits_by_class() {
    let dir = std::env::temp_dir().join(format!("lithos_cli_bin_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // No workspace: class 1.
    let o = lithos().arg("check").current_dir(&dir).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    // Bad verb: class 1.
    let o = lithos().arg("nope").current_dir(&dir).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    // Version: 0.
    let o = lithos()
        .arg("--version")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert!(
        String::from_utf8(o.stdout)
            .unwrap()
            .ends_with(" build=none\n")
    );
    // A workspace: the verb is not built, class 3.
    std::fs::write(dir.join("lithos.toml"), "[workspace]\nmembers = []\n").unwrap();
    let o = lithos().arg("check").current_dir(&dir).output().unwrap();
    assert_eq!(o.status.code(), Some(3));
    assert!(
        String::from_utf8(o.stderr)
            .unwrap()
            .contains("lithos: not built: check")
    );
}

#[test]
fn the_binary_catches_a_panic_without_the_default_message() {
    let o = lithos()
        .arg("--version")
        .env("LITHOS_TEST_INJECT", "panic")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(3));
    let err = String::from_utf8(o.stderr).unwrap();
    assert!(
        err.starts_with("lithos: tool defect: internal failure:"),
        "{err}"
    );
    assert!(!err.contains("panicked at"), "{err}");
}

#[test]
fn a_non_unicode_argument_is_m00104_not_a_panic() {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let bad = std::ffi::OsStr::from_bytes(&[0xff, 0xfe]);
        let o = lithos().arg(bad).output().unwrap();
        assert_eq!(o.status.code(), Some(1));
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let bad = std::ffi::OsString::from_wide(&[0xd800, 0x61]);
        let o = lithos().arg(bad).output().unwrap();
        assert_eq!(o.status.code(), Some(1));
        assert!(
            String::from_utf8(o.stdout)
                .unwrap()
                .starts_with("M00104 argument_unresolved")
        );
    }
}
