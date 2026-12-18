//! IC-MAGNETITE readers (lithos 10.2, 10.1 Spans; decisions N14-L332, N14-L419): rows 41, 101 to 103
//! of the slice 3 plan section 7. Inputs are the committed `examples/blinky` manifests and
//! string edits of them (plan 3.3, E1 and E3); no file is written.

use std::fs;
use std::path::Path;

use magnetite::{
    BenchScope, Dependency, Manifest, Package, ProductTable, Toolchain, WorkspacePolicy,
    product_of, read_manifest, read_package, root_package_name,
};
use regolith_diag::{Diagnostic, Registry, render_json, render_text};

const ZERO_HASH: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

fn blinky(rel: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples/blinky")
        .join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Code, file, line, column of a diagnostic, through the one printer.
fn place(d: &Diagnostic) -> (String, Option<(String, u64, u64)>) {
    let j = render_json(d, Registry::builtin()).expect("registered code");
    let code = j["code"].as_str().unwrap().to_owned();
    let span = j["span"].as_object().map(|s| {
        (
            s["file"].as_str().unwrap().to_owned(),
            s["line"].as_u64().unwrap(),
            s["col"].as_u64().unwrap(),
        )
    });
    (code, span)
}

fn text(d: &Diagnostic) -> String {
    render_text(d, Registry::builtin()).expect("registered code")
}

fn fix(d: &Diagnostic) -> String {
    let j = render_json(d, Registry::builtin()).expect("registered code");
    j["fixit"]["text"].as_str().unwrap_or("").to_owned()
}

fn refused_manifest(bytes: &str) -> Vec<Diagnostic> {
    match read_manifest("lithos.toml", bytes.as_bytes()) {
        Ok(m) => panic!("expected a refusal, read {m:?}"),
        Err(ds) => {
            assert!(!ds.is_empty(), "a refusal holds at least one diagnostic");
            ds
        }
    }
}

/// A product table as `(product, version, (file, line, col))`.
type ProductRow<'a> = (&'a str, Option<&'a str>, (String, u32, u32));

/// A dependency as `(name, version, path, (file, line, col))`.
type DepRow<'a> = (&'a str, &'a str, Option<&'a str>, (String, u32, u32));

// Row 41 (E3; 10.2: an unknown key is `M00104 argument_unresolved` naming the nearest keys; plan D2: one
// diagnostic, no cascade into a missing `members`).

#[test]
fn unknown_key_is_m00104() {
    let src = blinky("lithos.toml");
    assert!(src.contains("members = ["), "fixture changed");
    let edited = src.replacen("members = [", "member = [", 1);
    let ds = refused_manifest(&edited);
    assert_eq!(ds.len(), 1, "one diagnostic, no cascade: {ds:?}");
    let (code, span) = place(&ds[0]);
    assert_eq!(code, "M00104");
    // The key at its first character (10.1 Spans): line 6 of the example.
    assert_eq!(span, Some(("lithos.toml".to_owned(), 6, 1)));
    let printed = text(&ds[0]);
    assert!(
        printed.starts_with("M00104 argument_unresolved"),
        "{printed}"
    );
    assert!(
        printed.contains("members"),
        "the nearest name is printed: {printed}"
    );

    // A key of no table at all, written at the top.
    let ds = refused_manifest(&format!("editon = \"0.1\"\n{src}"));
    assert!(ds.iter().all(|d| place(d).0 == "M00104"), "{ds:?}");
    assert_eq!(place(&ds[0]).1, Some(("lithos.toml".to_owned(), 1, 1)));
    assert!(text(&ds[0]).contains("edition"), "{}", text(&ds[0]));
}

// Row 101 (E1; 10.2, 10.1 Spans N14-L419: a missing top-level key spans line 1 column 1, a key missing
// from a written table spans the table's header).
#[test]
fn a_missing_required_key_is_m00125_naming_the_line_to_add() {
    let src = blinky("lithos.toml");

    // E1: no `edition`.
    assert!(src.contains("edition = \"0.1\"\n"), "fixture changed");
    let ds = refused_manifest(&src.replacen("edition = \"0.1\"\n", "", 1));
    assert_eq!(ds.len(), 1, "{ds:?}");
    let (code, span) = place(&ds[0]);
    assert_eq!(code, "M00125");
    assert_eq!(span, Some(("lithos.toml".to_owned(), 1, 1)));
    let printed = text(&ds[0]);
    assert!(
        printed.starts_with("M00125 manifest_incomplete"),
        "{printed}"
    );
    assert!(printed.contains("`edition`"), "names the key: {printed}");
    assert!(
        fix(&ds[0]).contains("edition = \"0.1\""),
        "the line to add: {}",
        fix(&ds[0])
    );

    // `[toolchain] lithos` missing: spans the `[toolchain]` header (line 8), names the key.
    assert!(src.contains("lithos = \"0.1.0\"\n"), "fixture changed");
    let ds = refused_manifest(&src.replacen("lithos = \"0.1.0\"\n", "", 1));
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(
        place(&ds[0]),
        ("M00125".to_owned(), Some(("lithos.toml".to_owned(), 8, 1)))
    );
    assert!(text(&ds[0]).contains("lithos"), "{}", text(&ds[0]));
    assert!(
        fix(&ds[0]).contains("lithos = "),
        "the line to add: {}",
        fix(&ds[0])
    );

    // `[workspace] members` missing: spans the `[workspace]` header (line 5).
    let ds = refused_manifest(&src.replacen("members = [\"board\", \"blinky\"]\n", "", 1));
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(
        place(&ds[0]),
        ("M00125".to_owned(), Some(("lithos.toml".to_owned(), 5, 1)))
    );
    assert!(text(&ds[0]).contains("members"), "{}", text(&ds[0]));

    // The path is a label carried into every span, never opened (N14-L419).
    let ds = read_manifest(
        "ws/lithos.toml",
        src.replacen("edition = \"0.1\"\n", "", 1).as_bytes(),
    )
    .expect_err("refused");
    assert_eq!(place(&ds[0]).1, Some(("ws/lithos.toml".to_owned(), 1, 1)));
}

fn at(file: &str, line: u32, col: u32) -> (String, u32, u32) {
    (file.to_owned(), line, col)
}

// Row 102: field by field.
#[test]
fn the_blinky_manifests_read_to_their_values() {
    let m: Manifest = read_manifest("lithos.toml", blinky("lithos.toml").as_bytes())
        .unwrap_or_else(|ds| panic!("{:?}", ds.iter().map(text).collect::<Vec<_>>()));
    assert_eq!(m.edition, "0.1");
    assert_eq!(m.members, ["board", "blinky"]);
    assert_eq!(
        m.toolchain,
        Toolchain {
            lithos: "0.1.0".to_owned(),
            build: vec![("x86_64-linux".to_owned(), ZERO_HASH.to_owned())],
        }
    );
    let deps: Vec<DepRow<'_>> = m
        .dependencies
        .iter()
        .map(|d: &Dependency| {
            (
                d.name.as_str(),
                d.version.as_str(),
                d.path.as_deref(),
                at(&d.span.file, d.span.line, d.span.col),
            )
        })
        .collect();
    assert_eq!(
        deps,
        [
            (
                "lib.arm",
                "0.1.0",
                Some("pkgs/lib.arm"),
                at("lithos.toml", 13, 1)
            ),
            (
                "lib.st",
                "0.1.0",
                Some("pkgs/lib.st"),
                at("lithos.toml", 14, 1)
            ),
            (
                "lib.ti",
                "0.1.0",
                Some("pkgs/lib.ti"),
                at("lithos.toml", 16, 1)
            ),
            (
                "lib.bosch",
                "0.1.0",
                Some("pkgs/lib.bosch"),
                at("lithos.toml", 17, 1)
            ),
            (
                "lib.jst",
                "0.1.0",
                Some("pkgs/lib.jst"),
                at("lithos.toml", 18, 1)
            ),
            (
                "lib.tag_connect",
                "0.1.0",
                Some("pkgs/lib.tag_connect"),
                at("lithos.toml", 19, 1)
            ),
            (
                "lib.generic",
                "0.1.0",
                Some("pkgs/lib.generic"),
                at("lithos.toml", 20, 1)
            ),
        ]
    );
    let products: Vec<ProductRow<'_>> = m
        .products
        .iter()
        .map(|p: &ProductTable| {
            (
                p.product.as_str(),
                p.version.as_ref().map(|(v, _)| v.as_str()),
                at(&p.span.file, p.span.line, p.span.col),
            )
        })
        .collect();
    assert_eq!(
        products,
        [("quartzite", Some("0"), at("lithos.toml", 22, 1))]
    );
    assert!(m.unread.is_empty(), "{:?}", m.unread);
}

// Row 102: each path package of the example reads to its name and products.
#[test]
fn the_blinky_package_manifests_read_to_their_values() {
    for (rel, name, product) in [
        ("pkgs/lib.arm/lithos.toml", "lib.arm", &["quartzite"][..]),
        (
            "pkgs/lib.st/lithos.toml",
            "lib.st",
            &["cuprite", "quartzite"],
        ),
        ("pkgs/lib.ti/lithos.toml", "lib.ti", &["cuprite"]),
        ("pkgs/lib.bosch/lithos.toml", "lib.bosch", &["cuprite"]),
        ("pkgs/lib.jst/lithos.toml", "lib.jst", &["cuprite"]),
        (
            "pkgs/lib.tag_connect/lithos.toml",
            "lib.tag_connect",
            &["cuprite"],
        ),
        ("pkgs/lib.generic/lithos.toml", "lib.generic", &["cuprite"]),
    ] {
        let p: Package = read_package(rel, blinky(rel).as_bytes())
            .unwrap_or_else(|ds| panic!("{rel}: {:?}", ds.iter().map(text).collect::<Vec<_>>()));
        assert_eq!(p.name, name, "{rel}");
        assert_eq!(p.version, "0.1.0", "{rel}");
        assert_eq!(p.products, product, "{rel}");
        assert!(p.files.is_empty(), "{rel}: {:?}", p.files);
        assert!(p.unread.is_empty(), "{rel}: {:?}", p.unread);
    }
}

// Row 103 (10.2 Package manifest: `name`, `version`, `products` required; N14-L380).
/// A written member manifest; the examples carry none (N14-L435).
const MEMBER: &str =
    "[package]\nname = \"blinky\"\nversion = \"0.1.0\"\nproducts = [\"quartzite\"]\n";

#[test]
fn a_member_manifest_without_its_package_keys_is_m00125() {
    let rel = "blinky/lithos.toml";
    let src = MEMBER;
    for key in ["name", "version", "products"] {
        let line = src
            .lines()
            .find(|l| l.starts_with(key))
            .unwrap_or_else(|| panic!("fixture changed: {key}"));
        let edited = src.replacen(&format!("{line}\n"), "", 1);
        let ds = read_package(rel, edited.as_bytes()).expect_err(key);
        assert_eq!(ds.len(), 1, "{key}: {ds:?}");
        // A key missing from a written table spans its header, line 1 column 1 here.
        assert_eq!(
            place(&ds[0]),
            ("M00125".to_owned(), Some((rel.to_owned(), 1, 1))),
            "{key}"
        );
        let printed = text(&ds[0]);
        assert!(printed.contains(&format!("`{key}`")), "{key}: {printed}");
    }

    // The `name` line alone (the member manifest `lithos init` wrote before N14-L380).
    let ds = read_package(rel, b"[package]\nname = \"blinky\"\n").expect_err("refused");
    assert!(ds.iter().all(|d| place(d).0 == "M00125"), "{ds:?}");
    let all: String = ds.iter().map(text).collect();
    assert!(
        all.contains("`version`") && all.contains("`products`"),
        "{all}"
    );

    // No `[package]` table: a missing table spans line 1 column 1.
    let ds = read_package(rel, b"").expect_err("refused");
    assert!(ds.iter().all(|d| place(d).0 == "M00125"), "{ds:?}");
    assert_eq!(place(&ds[0]).1, Some((rel.to_owned(), 1, 1)));

    // A key outside the 10.2 package grammar is `M00104 argument_unresolved`, nearest name printed.
    let ds =
        read_package(rel, src.replacen("products", "product", 1).as_bytes()).expect_err("refused");
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(place(&ds[0]).0, "M00104");
    assert!(text(&ds[0]).contains("products"), "{}", text(&ds[0]));
}

/// A smallest root manifest whose `[workspace]` table holds `workspace`, then `rest`.
fn smallest(workspace: &str, rest: &str) -> String {
    format!(
        "edition = \"0.1\"\n[workspace]\n{workspace}\n[toolchain]\nlithos = \"0.1.0\"\n\
         build = {{ \"x86_64-linux\" = \"{ZERO_HASH}\" }}\n{rest}"
    )
}

fn read(src: &str) -> Manifest {
    read_manifest("lithos.toml", src.as_bytes())
        .unwrap_or_else(|ds| panic!("{:?}", ds.iter().map(text).collect::<Vec<_>>()))
}

// 10.2 product tables (N14-L434): `version` is optional.
#[test]
fn a_product_table_needs_no_version() {
    let m = read(&smallest("members = []", "[quartzite]\n"));
    assert_eq!(m.products.len(), 1);
    assert_eq!(m.products[0].version, None);
}

// 10.2 `[workspace]` (N14-L432): the version of a member that writes none.
#[test]
fn the_workspace_version_is_optional_and_read() {
    assert_eq!(read(&smallest("members = []", "")).version, None);
    let m = read(&smallest("members = []\nversion = \"1.2.0\"", ""));
    assert_eq!(m.version.as_deref(), Some("1.2.0"));
    assert!(m.unread.is_empty(), "{:?}", m.unread);
}

// 10.2 Members (N14-L433): no globs.
#[test]
fn a_glob_in_members_is_m00125_at_the_entry() {
    for glob in ["boards/*", "fw?", "m/[ab]", "{a,b}"] {
        let ds = refused_manifest(&smallest(&format!("members = [\"{glob}\"]"), ""));
        assert_eq!(ds.len(), 1, "{glob}: {ds:?}");
        assert_eq!(
            place(&ds[0]),
            ("M00125".to_owned(), Some(("lithos.toml".to_owned(), 3, 12))),
            "{glob}"
        );
        let t = text(&ds[0]);
        assert!(t.contains("glob") && t.contains(glob), "{t}");
    }
}

// 10.2 Members (N14-L433): `.` alone, or subdirectories only.
#[test]
fn the_root_is_a_member_only_alone() {
    for one in [".", "./"] {
        let m = read(&smallest(&format!("members = [\"{one}\"]"), ""));
        assert_eq!(m.members, [one]);
    }
    for both in [r#"".", "fw""#, r#""fw", ".""#] {
        let ds = refused_manifest(&smallest(&format!("members = [{both}]"), ""));
        assert_eq!(ds.len(), 1, "{both}: {ds:?}");
        assert_eq!(place(&ds[0]).0, "M00125");
        let t = text(&ds[0]);
        assert!(t.contains("only entry"), "{t}");
    }
    // The empty string names nothing.
    let ds = refused_manifest(&smallest("members = [\"\"]", ""));
    assert_eq!(place(&ds[0]).0, "M00125");
}

// 10.2 Members (N14-L432, N14-L433): the inferred products and the name of the member `.`.
#[test]
fn a_source_extension_names_its_product() {
    for (path, product) in [
        ("fw/a.qz", Some("quartzite")),
        ("a.gln", Some("galena")),
        ("a.cup", Some("cuprite")),
        ("a.hem", Some("hematite")),
        ("a.flu", Some("fluorite")),
        ("a.qzp", None),
        ("README.md", None),
        ("qz", None),
    ] {
        assert_eq!(product_of(path), product, "{path}");
    }
    for (dir, name) in [
        ("blink", "blink"),
        ("My-Board", "my_board"),
        ("2024 esc", "p_2024_esc"),
        ("lib.st", "lib.st"),
        ("a..b", "a.p_.b"),
    ] {
        assert_eq!(root_package_name(dir), name, "{dir}");
    }
}

const KEY: &str = "ed25519:<fixture public key>";

// 10.2 `[workspace]`: the two key tables, bare string or table entry.
#[test]
fn operator_and_lab_keys_are_read() {
    let m = read(&smallest(
        &format!(
            "members = []\n\
             operators = {{ ana = \"{KEY}\" }}\n\
             labs = {{ tl = {{ key = \"{KEY}\", valid = \"2026-01-01..=2099-12-31\", signs = [\"bench_result\"] }} }}"
        ),
        "",
    ));
    assert!(m.unread.is_empty(), "{:?}", m.unread);
    let (o, l) = (&m.operators[0], &m.labs[0]);
    assert_eq!((o.name.as_str(), o.key.as_str()), ("ana", KEY));
    assert_eq!((o.valid.as_ref(), o.signs.as_ref()), (None, None));
    assert_eq!(l.name, "tl");
    assert_eq!(
        l.valid,
        Some(("2026-01-01".to_owned(), "2099-12-31".to_owned()))
    );
    assert_eq!(l.signs, Some(vec!["bench_result".to_owned()]));
}

// 10.2 key entry: what its grammar refuses.
#[test]
fn a_key_entry_outside_its_grammar_is_refused() {
    for (entry, code, word) in [
        ("\"rsa:abc\"", "M00125", "ed25519:"),
        ("{ valid = \"2026-01-01..=2027-01-01\" }", "M00125", "key"),
        (
            "{ key = \"ed25519:x\", valid = \"2026\" }",
            "M00125",
            "valid",
        ),
        (
            "{ key = \"ed25519:x\", valid = \"2027-01-01..=2026-01-01\" }",
            "M00125",
            "valid",
        ),
        ("{ key = \"ed25519:x\", sign = [] }", "M00104", "signs"),
        ("7", "M00125", "ana"),
    ] {
        let ds = refused_manifest(&smallest(
            &format!("members = []\noperators = {{ ana = {entry} }}"),
            "",
        ));
        assert_eq!(place(&ds[0]).0, code, "{entry}: {ds:?}");
        assert!(text(&ds[0]).contains(word), "{entry}: {}", text(&ds[0]));
    }
}

// 10.2 `[policy]`: the written values, and the defaults of the unwritten ones.
#[test]
fn policy_reads_its_values_and_defaults() {
    let d = read(&smallest("members = []", "")).policy;
    assert_eq!(d, WorkspacePolicy::default());
    assert_eq!(
        (d.waivers, d.dep_waivers, d.retire_waivers, d.min_serials),
        (0, 0, 0, 3)
    );
    assert_eq!(d.retire_age_report_days, 90);
    assert_eq!(d.min_grade, "assumed");
    assert_eq!((d.eol_fail_serials, d.returns_fail_serials), (3, 3));
    assert!(!d.reworked_closes && d.admit_attested.is_empty() && d.admit_contract.is_empty());

    let m = read(&smallest(
        "members = []",
        "[policy]\nwaivers = 6\nmin_serials = 5\nretire_age_report = \"30d\"\n\
         admit_contract = [\"stub\"]\nreworked_closes = true\n",
    ));
    assert!(m.unread.is_empty(), "{:?}", m.unread);
    let p = m.policy;
    assert_eq!((p.waivers, p.min_serials), (6, 5));
    assert_eq!(p.retire_age_report_days, 30);
    assert_eq!(p.admit_contract, ["stub"]);
    assert!(p.reworked_closes);

    for (line, key) in [
        ("waivers = -1", "waivers"),
        ("waivers = \"1\"", "waivers"),
        ("retire_age_report = \"90\"", "retire_age_report"),
        ("admit_attested = \"x\"", "admit_attested"),
        ("reworked_closes = 1", "reworked_closes"),
        ("min_grade = 3", "min_grade"),
    ] {
        let ds = refused_manifest(&smallest("members = []", &format!("[policy]\n{line}\n")));
        assert_eq!(place(&ds[0]).0, "M00125", "{line}");
        assert!(text(&ds[0]).contains(key), "{line}: {}", text(&ds[0]));
    }
}

// 10.2 `[bench_scopes]` (N14-L503): `name = "article" | "rig"`; absent is empty; any other value is
// refused, never read as an article.
#[test]
fn bench_scopes_are_read_and_a_bad_value_is_refused() {
    assert!(read(&smallest("members = []", "")).bench_scopes.is_empty());
    let m = read(&smallest(
        "members = []",
        "[bench_scopes]\ndyno = \"article\"\nshaker = \"rig\"\n",
    ));
    assert_eq!(
        m.bench_scopes,
        [
            ("dyno".to_owned(), BenchScope::Article),
            ("shaker".to_owned(), BenchScope::Rig)
        ]
    );
    assert!(m.unread.is_empty(), "{:?}", m.unread);
    for line in ["dyno = \"field\"", "dyno = 1", "dyno = true"] {
        let ds = refused_manifest(&smallest(
            "members = []",
            &format!("[bench_scopes]\n{line}\n"),
        ));
        assert_eq!(place(&ds[0]).0, "M00125", "{line}");
        assert!(text(&ds[0]).contains("dyno"), "{line}: {}", text(&ds[0]));
    }
}

// 10.2 `[sim]`: `backends`, default `["host"]`; `target(..)` is never listed.
#[test]
fn sim_backends_are_read() {
    assert_eq!(read(&smallest("members = []", "")).sim_backends, ["host"]);
    let m = read(&smallest(
        "members = []",
        "[sim]\nbackends = [\"host\", \"renode\"]\n",
    ));
    assert_eq!(m.sim_backends, ["host", "renode"]);
    assert!(m.unread.is_empty(), "{:?}", m.unread);
    let ds = refused_manifest(&smallest(
        "members = []",
        "[sim]\nbackends = [\"target(stm32g474)\"]\n",
    ));
    assert_eq!(place(&ds[0]).0, "M00125");
    assert!(text(&ds[0]).contains("target("), "{}", text(&ds[0]));
}
