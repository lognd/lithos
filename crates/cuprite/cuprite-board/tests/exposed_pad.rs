//! E1 `C50103 internal_node_split` note `exposed_pad_net` (cuprite 7.3 pin kind `exposed_pad`,
//! 7.5 E1, decisions N14-C89, N14-C98), beyond the corpus case.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");
const REFUSE: &str = include_str!(
    "../../../../conformance/cuprite/C50103_internal_node_split__exposed_pad_net/refuse/src/board.cup"
);
const ACCEPT: &str = include_str!(
    "../../../../conformance/cuprite/C50103_internal_node_split__exposed_pad_net/accept/src/board.cup"
);

/// The case board under the one `use` line the corpus run adds, over the facets `facets`.
fn compile(board: &str, facets: &str) -> Result<Compiled, Failure> {
    let text = format!("use lib.fx.fx_ep;\n{board}");
    let fx = [(
        "lib.fx",
        Source {
            path: "lib.fx",
            text: facets,
        },
    )];
    compile_board(
        Source {
            path: "src/board.cup",
            text: &text,
        },
        &fx,
    )
}

fn refusal(out: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let at = format!("{}:{}", j["span"]["line"], j["span"]["col"]);
    (j["code"].as_str().unwrap_or_default().to_owned(), at)
}

#[test]
fn pad_off_the_net_of_its_joins_pin_is_refused_at_the_pad() {
    let (code, at) = refusal(compile(REFUSE, FX));
    assert_eq!(code, "C50103");
    assert_eq!(at, "10:35");
}

#[test]
fn pad_on_the_net_of_its_joins_pin_is_accepted() {
    assert!(compile(ACCEPT, FX).is_ok());
}

#[test]
fn joins_none_lets_the_pad_sit_anywhere() {
    let facets = FX.replace("joins: gnd", "joins: none");
    assert!(compile(REFUSE, &facets).is_ok());
}

#[test]
fn pad_listed_with_its_joins_pin_off_a_rail_is_still_one_list() {
    // The pad and its pin on one `net` line: the same list, so no split.
    let board = REFUSE
        .replace(
            "rail v3v3 from j1.vin { u1.vdd, u1.ep }",
            "rail v3v3 from j1.vin { u1.vdd }",
        )
        .replace(
            "ref gnd: ground { j1.gnd, u1.gnd }",
            "ref gnd: ground { j1.gnd, u1.gnd, u1.ep }",
        );
    assert!(compile(&board, FX).is_ok());
}
