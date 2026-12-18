//! The differential runner (lithos 11.11): byte-compare `a/` against `b/` and against the golden
//! image hash; every missing piece fails closed.

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lithos_conformance::differential::{
    Member, Plan, parse_golden, plan_for_case, run_differential,
};
use lithos_conformance::image::{image_hash, loadable_bytes, sha256_hex};
use lithos_conformance::runner::{Invocation, Invoker, Outcome, Raw, Scratch, run_case};

/// An ELF32 little-endian image with one `PT_LOAD` of `payload`, then `tail` outside any segment.
fn elf(payload: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut e = vec![0u8; 84];
    e[..4].copy_from_slice(b"\x7fELF");
    e[4] = 1;
    e[5] = 1;
    e[0x1c..0x20].copy_from_slice(&52u32.to_le_bytes());
    e[0x2a..0x2c].copy_from_slice(&32u16.to_le_bytes());
    e[0x2c..0x2e].copy_from_slice(&1u16.to_le_bytes());
    e[52..56].copy_from_slice(&1u32.to_le_bytes());
    e[56..60].copy_from_slice(&84u32.to_le_bytes());
    e[68..72].copy_from_slice(&u32::try_from(payload.len()).expect("small").to_le_bytes());
    e.extend_from_slice(payload);
    e.extend_from_slice(tail);
    e
}

#[test]
fn sha256_matches_the_standard_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // two blocks
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn only_the_loadable_bytes_are_compared() {
    let a = elf(b"code", b"debug one");
    let b = elf(b"code", b"a different debug section");
    assert_eq!(loadable_bytes(&a).expect("loads"), b"code");
    assert_eq!(image_hash(&a), image_hash(&b));
    assert_ne!(image_hash(&a), image_hash(&elf(b"c0de", b"")));
}

#[test]
fn a_non_elf_image_is_refused() {
    assert!(loadable_bytes(b"not an elf").is_err());
}

#[test]
fn an_elf_without_loadable_bytes_is_refused() {
    let mut none = elf(b"x", b"");
    none[52] = 2; // PT_DYNAMIC: nothing loadable
    assert!(loadable_bytes(&none).is_err());
}

#[test]
fn a_segment_past_the_end_of_the_file_is_refused() {
    let mut past = elf(b"x", b"");
    past[68] = 200; // p_filesz past the end of the file
    assert!(loadable_bytes(&past).is_err());
}

#[test]
fn a_truncated_header_is_refused() {
    assert!(loadable_bytes(&elf(b"x", b"")[..40]).is_err());
}

#[test]
fn a_golden_file_is_exact() {
    let h = format!("sha256:{}", sha256_hex(b"x"));
    assert_eq!(
        parse_golden(&format!("# build\nm {h}\n"))
            .expect("ok")
            .len(),
        1
    );
    assert!(parse_golden("m sha256:abc").is_err(), "short hash");
    assert!(
        parse_golden(&format!("m {}", h.to_uppercase())).is_err(),
        "upper case"
    );
    assert!(parse_golden(&format!("m {h}\nm {h}")).is_err(), "twice");
    assert!(parse_golden("m").is_err(), "no hash");
}

/// A fake product: a check exits `check_exit`; a build exits `build_exit` and writes the image
/// of its side (`a/` or `b/`) unless `write_image` is false.
struct Fake {
    check_exit: i32,
    build_exit: i32,
    write_image: bool,
    a: Vec<u8>,
    b: Vec<u8>,
    image: &'static str,
    calls: RefCell<Vec<String>>,
}

impl Fake {
    fn new(a: Vec<u8>, b: Vec<u8>) -> Fake {
        Fake {
            check_exit: 0,
            build_exit: 0,
            write_image: true,
            a,
            b,
            image: IMAGE,
            calls: RefCell::default(),
        }
    }
}

const IMAGE: &str = "derived/quartzite/m/@default.elf";

impl Invoker for Fake {
    fn invoke(&self, inv: &Invocation) -> io::Result<Raw> {
        let side = inv
            .cwd
            .file_name()
            .expect("side")
            .to_string_lossy()
            .into_owned();
        self.calls.borrow_mut().push(format!(
            "{side}: {} {}",
            inv.program.display(),
            inv.args.join(" ")
        ));
        let exit = if inv.args.first().is_some_and(|a| a == "check") {
            self.check_exit
        } else {
            if self.build_exit == 0 && self.write_image {
                let path = inv.cwd.join(self.image);
                fs::create_dir_all(path.parent().expect("parent"))?;
                fs::write(path, if side == "a" { &self.a } else { &self.b })?;
            }
            self.build_exit
        };
        Ok(Raw {
            exit: Some(exit),
            stdout: Vec::new(),
        })
    }
}

fn plan() -> Plan {
    Plan {
        checks: vec![vec!["lithos".to_owned(), "check".to_owned()]],
        members: vec![Member {
            name: "m".to_owned(),
            build: vec!["qz".to_owned(), "build".to_owned()],
            image: PathBuf::from(IMAGE),
        }],
    }
}

/// A case directory with `a/`, `b/` and, when `golden` is given, `golden.txt`.
fn case(root: &Path, golden: Option<&str>) -> PathBuf {
    let dir = root.join("c");
    for side in ["a", "b"] {
        fs::create_dir_all(dir.join(side)).expect("mkdir");
        fs::write(
            dir.join(side).join("lithos.toml"),
            "[workspace]\nmembers = [\"m\"]\n",
        )
        .expect("manifest");
    }
    if let Some(g) = golden {
        fs::write(dir.join("golden.txt"), g).expect("golden");
    }
    dir
}

fn golden_of(image: &[u8]) -> String {
    format!("# qz build\nm {}\n", image_hash(image).expect("hash"))
}

fn run(fake: &Fake, golden: Option<&str>) -> Outcome {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), golden);
    run_differential(&dir, &plan(), &[], fake)
}

fn failed(o: &Outcome) -> String {
    match o {
        Outcome::Fail(m) => m.join("\n"),
        other => panic!("want fail, got {other:?}"),
    }
}

#[test]
fn equal_images_matching_the_golden_pass() {
    let img = elf(b"code", b"debug a");
    let fake = Fake::new(img.clone(), elf(b"code", b"debug b"));
    assert_eq!(run(&fake, Some(&golden_of(&img))), Outcome::Pass);
    let calls = fake.calls.borrow().join("|");
    assert!(
        calls.contains("a: lithos check") && calls.contains("b: lithos check"),
        "{calls}"
    );
    assert!(
        calls.contains("a: qz build") && calls.contains("b: qz build"),
        "{calls}"
    );
}

#[test]
fn a_difference_between_a_and_b_fails_as_erasure_violated() {
    let a = elf(b"code", b"");
    let fake = Fake::new(a.clone(), elf(b"c0de", b""));
    let msg = failed(&run(&fake, Some(&golden_of(&a))));
    assert!(
        msg.contains("R26345 erasure_violated") && msg.contains("`m`"),
        "{msg}"
    );
}

#[test]
fn a_build_that_no_longer_matches_the_golden_fails() {
    let old = elf(b"code", b"");
    let new = elf(b"code!", b"");
    let fake = Fake::new(new.clone(), new);
    let msg = failed(&run(&fake, Some(&golden_of(&old))));
    assert!(msg.contains("differs from its golden"), "{msg}");
}

#[test]
fn a_missing_golden_fails_closed_before_anything_runs() {
    let img = elf(b"code", b"");
    let fake = Fake::new(img.clone(), img);
    let msg = failed(&run(&fake, None));
    assert!(msg.contains("golden.txt"), "{msg}");
    assert!(
        fake.calls.borrow().is_empty(),
        "nothing runs without a golden"
    );
}

#[test]
fn a_member_with_no_golden_line_and_a_bad_golden_file_fail() {
    let img = elf(b"code", b"");
    let fake = Fake::new(img.clone(), img.clone());
    let other = format!("other {}\n", image_hash(&img).expect("hash"));
    assert!(failed(&run(&fake, Some(&other))).contains("no line for member `m`"));
    assert!(failed(&run(&fake, Some("m sha256:zz"))).contains("golden.txt"));
}

#[test]
fn a_check_or_build_that_does_not_exit_zero_fails() {
    let img = elf(b"code", b"");
    let g = golden_of(&img);
    let mut fake = Fake::new(img.clone(), img.clone());
    fake.check_exit = 3;
    assert!(failed(&run(&fake, Some(&g))).contains("exited Some(3)"));
    let mut fake = Fake::new(img.clone(), img.clone());
    fake.build_exit = 1;
    assert!(failed(&run(&fake, Some(&g))).contains("build m"));
}

#[test]
fn a_build_that_writes_no_image_fails() {
    let img = elf(b"code", b"");
    let g = golden_of(&img);
    let mut fake = Fake::new(img.clone(), img);
    fake.write_image = false;
    assert!(failed(&run(&fake, Some(&g))).contains("image"));
}

const STANZA: &str = "schema = 1\nkind = \"differential\"\ncode = \"R26345\"\nslug = \"erasure_violated\"\nstage = 2\nemitter = \"kernel(ledger_join)\"\nedit = \"b\"\n[run]\nverb = \"build\"\n";

/// A passing one-member case: scratch dir, case dir, image and the `lithos` path of the install.
fn member_case() -> (Scratch, PathBuf, Vec<u8>, PathBuf) {
    let tmp = Scratch::new().expect("tmp");
    let img = elf(b"code", b"");
    let dir = case(tmp.path(), Some(&golden_of(&img)));
    fs::write(dir.join("expect.toml"), STANZA).expect("stanza");
    for side in ["a", "b"] {
        fs::create_dir_all(dir.join(side).join("m")).expect("mkdir");
        fs::write(dir.join(side).join("m").join("m.qz"), "").expect("source");
    }
    let lithos = tmp.path().join("install").join("bin").join("lithos");
    (tmp, dir, img, lithos)
}

#[test]
fn run_case_runs_lithos_check_then_qz_build_per_quartzite_member() {
    let (_tmp, dir, img, lithos) = member_case();
    let fake = Fake::new(img.clone(), img);
    assert_eq!(run_case(&dir, &lithos, &fake), Outcome::Pass);
    let calls = fake.calls.borrow().join("|");
    assert!(
        calls.contains("lithos check") && calls.contains("qz build"),
        "{calls}"
    );
}

/// A toolchain whose `lithos check` is the not-built stub (exit 3) cannot pass a case.
#[test]
fn a_stub_lithos_check_fails_the_case() {
    let (_tmp, dir, _img, lithos) = member_case();
    let mut stub = Fake::new(elf(b"code", b""), elf(b"code", b""));
    stub.check_exit = 3;
    assert!(failed(&run_case(&dir, &lithos, &stub)).contains("exited Some(3)"));
}

#[test]
fn a_stub_differential_case_is_uncased_and_edit_e_is_not_run() {
    let tmp = Scratch::new().expect("tmp");
    let img = elf(b"code", b"");
    let dir = case(tmp.path(), Some(&golden_of(&img)));
    let lithos = tmp.path().join("lithos");
    let fake = Fake::new(img.clone(), img);
    fs::write(
        dir.join("expect.toml"),
        STANZA.replace("kind", "status = \"stub\"\nkind"),
    )
    .expect("s");
    assert!(matches!(
        run_case(&dir, &lithos, &fake),
        Outcome::Uncased(_)
    ));
}

#[test]
fn edit_e_is_not_run() {
    let tmp = Scratch::new().expect("tmp");
    let img = elf(b"code", b"");
    let dir = case(tmp.path(), Some(&golden_of(&img)));
    let lithos = tmp.path().join("lithos");
    let fake = Fake::new(img.clone(), img);
    let e = STANZA.replace("edit = \"b\"", "edit = \"e\"\nflags = [[\"--x\"]]");
    fs::write(dir.join("expect.toml"), e).expect("s");
    assert!(matches!(run_case(&dir, &lithos, &fake), Outcome::NotRun(_)));
    assert!(fake.calls.borrow().is_empty());
}

#[test]
fn plan_for_case_checks_then_builds_each_quartzite_member() {
    let (_tmp, dir, _img, lithos) = member_case();
    let plan = plan_for_case(&dir, Some("b"), Some("build"), false, &lithos).expect("plan");
    assert_eq!(plan.checks.len(), 1);
    assert_eq!(plan.checks[0][1], "check");
    assert_eq!(plan.members.len(), 1);
    assert_eq!(plan.members[0].name, "m");
    assert_eq!(plan.members[0].build, vec!["qz", "build"]);
    assert!(plan.members[0].image.ends_with("@default.elf"));
}

#[test]
fn plan_for_case_names_a_variant_image() {
    let (_tmp, dir, _img, lithos) = member_case();
    let plan = plan_for_case(&dir, Some("b"), Some("build fast"), false, &lithos).expect("plan");
    assert_eq!(plan.members[0].build, vec!["qz", "build", "fast"]);
    assert!(plan.members[0].image.ends_with("@fast.elf"));
}

#[test]
fn plan_for_case_refuses_what_it_does_not_compare() {
    let (_tmp, dir, _img, lithos) = member_case();
    assert!(plan_for_case(&dir, Some("e"), None, false, &lithos).is_err());
    assert!(plan_for_case(&dir, Some("b"), None, true, &lithos).is_err());
    fs::remove_file(dir.join("a").join("m").join("m.qz")).expect("rm");
    assert!(plan_for_case(&dir, Some("b"), None, false, &lithos).is_err());
}

// ---- the G.1 corpus cases (LC1): qz_g1_rename and qz_g1_noclaims ----

const G1_IMAGE: &str = "derived/quartzite/firmware/@default.elf";

fn corpus_case(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../conformance/lithos/differential")
        .join(name)
}

/// Every file under `dir`, relative, sorted, with its text.
fn tree(dir: &Path) -> Vec<(PathBuf, String)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .expect("readable")
            .map(|e| e.expect("entry").path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).expect("rel").to_path_buf();
                out.push((rel, fs::read_to_string(&p).unwrap_or_default()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out
}

fn text_of(files: &[(PathBuf, String)], path: &str) -> String {
    files
        .iter()
        .find(|(p, _)| p == Path::new(path))
        .map_or_else(|| panic!("{path} is not in the tree"), |(_, t)| t.clone())
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("mkdir");
    for e in fs::read_dir(from).expect("readable") {
        let p = e.expect("entry").path();
        let dst = to.join(p.file_name().expect("name"));
        if p.is_dir() {
            copy_dir(&p, &dst);
        } else {
            fs::copy(&p, &dst).expect("copy");
        }
    }
}

/// The case copied to scratch with `status = "stub"` removed, so the runner runs it.
fn unstubbed(name: &str) -> (Scratch, PathBuf) {
    let tmp = Scratch::new().expect("tmp");
    let dst = tmp.path().join(name);
    copy_dir(&corpus_case(name), &dst);
    let stanza = fs::read_to_string(dst.join("expect.toml")).expect("stanza");
    assert!(
        stanza.contains("status = \"stub\""),
        "LC1 keeps the case a stub"
    );
    fs::write(
        dst.join("expect.toml"),
        stanza.replace("status = \"stub\"\n", ""),
    )
    .expect("w");
    (tmp, dst)
}

#[test]
fn the_g1_cases_have_both_workspaces_and_a_golden() {
    for name in ["qz_g1_rename", "qz_g1_noclaims"] {
        let case = corpus_case(name);
        for side in ["a", "b"] {
            let files = tree(&case.join(side));
            let paths: Vec<&Path> = files.iter().map(|(p, _)| p.as_path()).collect();
            assert!(
                paths.contains(&Path::new("lithos.toml")),
                "{name}/{side}: {paths:?}"
            );
            assert!(
                paths.contains(&Path::new("firmware").join("esc.qz").as_path()),
                "{name}/{side}"
            );
            assert!(
                paths
                    .iter()
                    .all(|p| !p.starts_with("derived") && !p.starts_with(".lithos")),
                "{name}/{side} holds a generated file"
            );
        }
        let golden = parse_golden(&fs::read_to_string(case.join("golden.txt")).expect("golden"))
            .expect("golden parses");
        assert_eq!(golden.keys().collect::<Vec<_>>(), ["firmware"], "{name}");
        assert_ne!(
            tree(&case.join("a")),
            tree(&case.join("b")),
            "{name}: b is a with the edit"
        );
        let card = fs::read_to_string(case.join("card.md")).expect("card");
        assert!(
            card.contains("join: not run (M1)"),
            "{name} card says the join is not run"
        );
    }
}

#[test]
fn the_rename_case_renames_every_alias_a_declares_and_nothing_else() {
    let case = corpus_case("qz_g1_rename");
    let (a, b) = (tree(&case.join("a")), tree(&case.join("b")));
    let step = "firmware/tests/current_step.qz";
    let (ta, tb) = (text_of(&a, step), text_of(&b, step));
    assert!(ta.contains("unit amp = A;") && ta.contains("unit volt = V;"));
    assert!(
        !tb.contains("unit amp =")
            && !tb.contains("unit volt =")
            && !tb.contains("0amp ->")
            && !tb.contains("5amp,")
    );
    assert!(tb.contains("unit ampere_name = A;") && tb.contains("unit volt_name = V;"));
    let others = |t: &[(PathBuf, String)]| -> Vec<(PathBuf, String)> {
        t.iter()
            .filter(|(p, _)| p != Path::new(step))
            .cloned()
            .collect()
    };
    assert_eq!(others(&a), others(&b), "only the aliased file differs");
}

#[test]
fn the_noclaims_case_removes_inline_claim_rows_and_keeps_the_exceptions() {
    let case = corpus_case("qz_g1_noclaims");
    let (a, b) = (tree(&case.join("a")), tree(&case.join("b")));
    let count = |t: &[(PathBuf, String)], needle: &str| -> usize {
        t.iter().map(|(_, s)| s.matches(needle).count()).sum()
    };
    assert_eq!(count(&a, "\nrequire i_bound"), 1);
    assert_eq!(count(&b, "\nrequire "), 0, "no firmware require row");
    assert_eq!(count(&a, "    require "), 10);
    assert_eq!(
        count(&b, "    require "),
        2,
        "only require hard_fault and the progress row stay"
    );
    assert!(text_of(&b, "board/esc_a.cup").contains("require hard_fault:"));
    assert_eq!(count(&a, "    expect "), 1);
    assert_eq!(count(&b, "    expect "), 0);
    for kept in [
        "progress vbus_clamp:",
        "unmodelled rel_eps",
        "variant release",
    ] {
        assert_eq!(count(&a, kept), count(&b, kept), "{kept} stays");
    }
}

#[test]
fn the_rename_case_plans_the_firmware_build_and_the_noclaims_case_is_not_run() {
    let lithos = PathBuf::from("lithos");
    let plan = plan_for_case(
        &corpus_case("qz_g1_rename"),
        Some("a"),
        Some("build"),
        false,
        &lithos,
    )
    .expect("plan");
    assert_eq!(plan.members.len(), 1);
    assert_eq!(plan.members[0].name, "firmware");
    assert_eq!(plan.members[0].build, vec!["qz", "build"]);
    assert_eq!(plan.members[0].image, PathBuf::from(G1_IMAGE));
    // edit (b) with a cuprite member: its canonical body is not compared yet; never a pass.
    let why = plan_for_case(
        &corpus_case("qz_g1_noclaims"),
        Some("b"),
        Some("build"),
        false,
        &lithos,
    )
    .expect_err("not run");
    assert!(why.contains("`board`"), "{why}");
}

/// A `lithos check` that exits 3 (the stub of this toolchain) fails both cases; neither is
/// skipped and neither passes.
#[test]
fn a_stub_lithos_check_fails_closed_on_the_g1_cases() {
    let img = elf(b"code", b"");
    let mut fake = Fake::new(img.clone(), img);
    fake.image = G1_IMAGE;
    fake.check_exit = 3;
    let (_t, rename) = unstubbed("qz_g1_rename");
    let lithos = rename.join("lithos");
    let msg = failed(&run_case(&rename, &lithos, &fake));
    assert!(
        msg.contains("check") && msg.contains("exited Some(3)"),
        "{msg}"
    );
    let (_t2, noclaims) = unstubbed("qz_g1_noclaims");
    let out = run_case(&noclaims, &noclaims.join("lithos"), &fake);
    assert!(matches!(out, Outcome::NotRun(_)), "{out:?}");
}

/// A fake image is never the golden: a build that does not produce the recorded bytes fails.
#[test]
fn a_fake_image_does_not_match_the_g1_golden() {
    let img = elf(b"code", b"");
    let mut fake = Fake::new(img.clone(), img);
    fake.image = G1_IMAGE;
    let (_t, rename) = unstubbed("qz_g1_rename");
    let msg = failed(&run_case(&rename, &rename.join("lithos"), &fake));
    assert!(msg.contains("differs from its golden"), "{msg}");
}
