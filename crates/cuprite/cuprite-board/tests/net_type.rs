//! E3 `C50303 net_type_mismatch` (cuprite 7.3 `net`, decisions N14-C62 and N14-C80), beyond the
//! corpus cases: a net's declared type against the output model of the drivers that reach it.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// One board of the fixture parts: `body` follows the header lines.
fn board(body: &str) -> String {
    format!(
        r#"use lib.fx.fx_out;
use lib.fx.fx_od;
use lib.fx.fx_in;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  {body}
}}
"#
    )
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let facets = [(
        "lib.fx",
        Source {
            path: "lib.fx",
            text: FX,
        },
    )];
    let source = Source {
        path: "src/board.cup",
        text,
    };
    compile_board(source, &facets)
}

/// Code and message of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    (text(&j["code"]), text(&j["message"]))
}

const TWO_OUTPUTS: &str = "part a: fx_out;\n  part b: fx_out;\n  part c: fx_in;\n  ";

#[test]
fn two_push_pull_outputs_on_an_open_drain_net_are_refused_naming_both() {
    let body = format!("{TWO_OUTPUTS}net n: open_drain {{ a.o, b.o, c.i }}");
    let (code, message) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50303");
    assert!(
        message.contains("a.o") && message.contains("b.o"),
        "{message}"
    );
    assert!(message.contains("push_pull"), "{message}");
}
