//! The case forms of decisions N14-Q242 and N14-Q243 (slice 2 plan row 76; quartzite 29.5.7
//! `case.toml` `waits` and `[[then]]`, the from-source `e2e` case and `source.toml`).
//!
//! The readers are strict (a corpus typo fails as a corpus defect, never as a pass), so each form is
//! read once as written and then refused once per way it can be wrong.

use std::fs;
use std::path::PathBuf;

use quartzite_corpus::{self as corpus, CaseKind, SourceToml, ThenRow, read_case, read_source};

/// A fresh scratch case directory under the system temp directory.
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "quartzite_corpus_forms_{}_{name}",
        std::process::id()
    ));
    if d.exists() {
        fs::remove_dir_all(&d).expect("scratch dir");
    }
    fs::create_dir_all(&d).expect("scratch dir");
    d
}

const HEAD: &str = "entry = \"reset\"
args = []
ram = \"reset\"
step_limit = 10000
script = []
";

const MAP: &str = "
[map]
stack = [\"0x2001fc00\", \"0x20020000\"]
symbols = { }
extents = { }
";

fn case_with(name: &str, text: &str) -> Result<corpus::CaseToml, String> {
    let d = scratch(name);
    fs::write(d.join("case.toml"), text).expect("write case.toml");
    read_case(&d)
}

const SOURCE: &str = "program = \"blinky\"
sources = [\"examples/blinky/blinky/blinky.qz\"]
carries = [\"conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart\"]
facts = [\"conformance/quartzite/_fixtures/g4/cortex_m4.qzp\", \"conformance/quartzite/_fixtures/g4/stm32g474.qzf\"]
";

fn source_with(name: &str, text: &str, extra: &[&str]) -> Result<SourceToml, String> {
    let d = scratch(name);
    fs::write(d.join("source.toml"), text).expect("write source.toml");
    for f in extra {
        if f.ends_with('/') {
            fs::create_dir_all(d.join(f)).expect("extra dir");
        } else {
            fs::write(d.join(f), "").expect("extra file");
        }
    }
    read_source(&d)
}

/// Row 76 (29.5.7; decisions N14-Q242, N14-Q243): `waits` and `[[then]]` read with their defaults,
/// `source.toml` reads as written, and each malformed form is refused rather than read.
#[test]
#[allow(clippy::too_many_lines)] // one row: each form read once, then each refusal
fn case_toml_reads_waits_then_and_source_strictly() {
    // No `waits`, no `[[then]]`: the slice 1 form, unchanged.
    let c = case_with("plain", &format!("{HEAD}{MAP}")).expect("slice 1 form");
    assert_eq!(c.waits, 0, "waits defaults to 0 (the run states none)");
    assert!(c.then.is_empty());

    // `waits` and two `[[then]]` rows: one by entry with its defaults, one by vector.
    let text = format!(
        "{HEAD}waits = 1
{MAP}
[[then]]
entry = \"tick\"

[[then]]
vector = 70
times = 500
script = [\"0x00000001\"]
waits = 2
"
    );
    let c = case_with("then", &text).expect("waits and then");
    assert_eq!(c.waits, 1);
    assert_eq!(
        c.then,
        vec![
            ThenRow {
                entry: Some("tick".into()),
                vector: None,
                times: 1,
                script: vec![],
                waits: 0,
            },
            ThenRow {
                entry: None,
                vector: Some(70),
                times: 500,
                script: vec!["0x00000001".into()],
                waits: 2,
            },
        ]
    );

    // A from-source `[map]` holds `stack` alone.
    let c = case_with(
        "map_stack_only",
        &format!("{HEAD}\n[map]\nstack = [\"0x2001fc00\", \"0x20020000\"]\n"),
    )
    .expect("[map] with stack only");
    assert!(c.map.symbols.is_empty() && c.map.extents.is_empty());

    // Refused `case.toml` forms.
    let bad_cases = [
        (
            "both",
            format!("{HEAD}{MAP}\n[[then]]\nentry = \"tick\"\nvector = 2\n"),
        ),
        ("neither", format!("{HEAD}{MAP}\n[[then]]\ntimes = 2\n")),
        (
            "times0",
            format!("{HEAD}{MAP}\n[[then]]\nentry = \"tick\"\ntimes = 0\n"),
        ),
        (
            "unknown_then_key",
            format!("{HEAD}{MAP}\n[[then]]\nentry = \"tick\"\nargs = []\n"),
        ),
        (
            "then_script_hex",
            format!("{HEAD}{MAP}\n[[then]]\nentry = \"tick\"\nscript = [\"1\"]\n"),
        ),
        ("negative_waits", format!("{HEAD}waits = -1\n{MAP}")),
        ("string_waits", format!("{HEAD}waits = \"1\"\n{MAP}")),
        (
            "negative_vector",
            format!("{HEAD}{MAP}\n[[then]]\nvector = -1\n"),
        ),
    ];
    for (name, text) in bad_cases {
        assert!(
            case_with(name, &text).is_err(),
            "case.toml `{name}` was read, not refused"
        );
    }

    // `source.toml` as 29.5.7 prints it.
    let s = source_with("source", SOURCE, &["case.toml"]).expect("source.toml");
    assert_eq!(s.program, "blinky");
    assert_eq!(s.sources, ["examples/blinky/blinky/blinky.qz"]);
    assert_eq!(
        s.carries,
        ["conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart"]
    );
    assert_eq!(s.facts.len(), 2);

    // The paths are read against the repository root; the source of 29.5.7's example exists.
    assert!(
        corpus::repo_root().join(&s.sources[0]).is_file(),
        "repo_root() joins a source.toml path to an existing file"
    );

    // Refused `source.toml` forms, and a from-source case that holds a hand-written-build file.
    let bad_sources: [(&str, String, &[&str]); 8] = [
        ("unknown_key", format!("{SOURCE}units = []\n"), &[]),
        ("no_facts", SOURCE.replace("facts = [", "fects = ["), &[]),
        (
            "empty_sources",
            SOURCE.replace("[\"examples/blinky/blinky/blinky.qz\"]", "[]"),
            &[],
        ),
        (
            "absolute",
            SOURCE.replace("\"examples/", "\"/examples/"),
            &[],
        ),
        (
            "dotdot",
            SOURCE.replace("\"examples/", "\"../examples/"),
            &[],
        ),
        (
            "backslash",
            SOURCE.replace("examples/blinky/blinky", "examples\\\\blinky"),
            &[],
        ),
        ("with_units", SOURCE.to_owned(), &["units/"]),
        ("with_regions", SOURCE.to_owned(), &["regions.toml"]),
    ];
    for (name, text, extra) in bad_sources {
        assert!(
            source_with(name, &text, extra).is_err(),
            "source.toml `{name}` was read, not refused"
        );
    }

    // The corpus: `e2e/then_counter` names its handler by vector; a from-source case is no `E2e`
    // case and every `E2eSource` case reads.
    let tc = corpus::find(CaseKind::E2e, "then_counter").expect("corpus: e2e/then_counter");
    let c = read_case(&tc.path).expect("e2e/then_counter case.toml");
    assert_eq!(c.waits, 1);
    assert_eq!(c.then.len(), 1);
    assert_eq!(c.then[0].vector, Some(2));
    assert_eq!(c.then[0].times, 3);
    for c in corpus::cases(CaseKind::E2eSource) {
        assert!(
            corpus::find(CaseKind::E2e, &c.name).is_none(),
            "e2e/{} is both kinds",
            c.name
        );
        read_source(&c.path).unwrap_or_else(|e| panic!("e2e/{}: {e}", c.name));
        read_case(&c.path).unwrap_or_else(|e| panic!("e2e/{}: {e}", c.name));
    }
}
