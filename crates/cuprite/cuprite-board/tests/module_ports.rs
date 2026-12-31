//! The ports of a module read through its instances (cuprite 7.3 Instances, 7.5 E1, decisions
//! N14-M247, N14-C75, N14-C82): `<inst>.<port>.<role>` is a member of a parent net, and a role
//! of an instance port left in no list is `C50101 unconnected_pin`. Fail closed: a port or role
//! the reader cannot name stays not built.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

fn compile(text: &str) -> Result<Compiled, Failure> {
    let pk = [("lib.fx", FX)];
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(name, text)| (*name, Source { path: name, text }))
        .collect();
    let board = Source {
        path: "src/board.cup",
        text,
    };
    compile_board(board, &facets)
}

/// A module `chan` with one port `din` of proto `proto`, and a board that places it as `ch`
/// with `members` as the members of net `d`.
fn board(proto: &str, members: &str) -> String {
    let net = if members.is_empty() {
        "unused { u1.o }: nc;".to_owned()
    } else {
        format!("net d: push_pull {{ {members} }}")
    };
    format!(
        "use lib.fx.fx_out;\nuse lib.fx.fx_in;\nmodule chan() {{\n  port din: {proto} {{ transient: none(because: \"fixture\") }}\n  \
         part c: fx_in;\n  net d_in: push_pull {{ din.sig, c.i }}\n}}\n\n\
         board t rev a {{\n  boundary {{ temp_amb: -20degC..=60degC source \"fixture\" }}\n  \
         derating: none;\n  layout: none source \"fixture\";\n  power_mode run;\n  \
         part u1: fx_out;\n  inst ch = chan();\n  {net}\n}}\n"
    )
}

/// The code of the first diagnostic of a refusal.
fn first_code(out: Result<Compiled, Failure>) -> String {
    match out {
        Err(Failure::User(ds)) => ds[0].code().to_string(),
        other => panic!("a refusal with a code was expected: {other:?}"),
    }
}

#[test]
fn a_signal_role_of_an_instance_port_is_a_net_member() {
    let c = compile(&board("Signal.in", "u1.o, ch.din.sig")).expect("accepted");
    assert!(
        c.erc.complete,
        "the instance is expanded: the netlist is complete"
    );
}

#[test]
fn a_signal_role_of_an_instance_port_left_in_no_list_is_c50101() {
    let Err(Failure::User(ds)) = compile(&board("Signal.in", "")) else {
        panic!("an unconnected instance role must be refused");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    assert_eq!(d.code().to_string(), "C50101", "{d:?}");
    let what = format!("{d:?}");
    assert!(what.contains("ch.din.sig"), "{what}");
    assert!(
        what.contains(":15:8") || what.contains("line: 15"),
        "{what}"
    );
}

#[test]
fn a_role_the_proto_does_not_have_stays_not_built() {
    let out = compile(&board("Signal.in", "u1.o, ch.din.nope"));
    assert_eq!(first_code(out), "R20201");
}

#[test]
fn a_port_with_no_role_word_stays_not_built() {
    let out = compile(&board("Signal.in", "u1.o, ch.din"));
    assert_eq!(first_code(out), "C50104");
}

#[test]
fn a_port_of_an_unlisted_proto_stays_not_built() {
    let out = compile(&board("Mystery.thing", "u1.o, ch.din.sig"));
    assert!(matches!(out, Err(Failure::NotBuilt { .. })), "{out:?}");
}

#[test]
fn a_word_that_is_no_port_is_still_c53135() {
    let Err(Failure::User(ds)) = compile(&board("Signal.in", "u1.o, ch.c.i")) else {
        panic!("a reach into the block must be refused");
    };
    assert_eq!(ds[0].code().to_string(), "C53135");
}

#[test]
fn an_instance_role_in_two_nets_is_c53146() {
    let mut text = board("Signal.in", "u1.o, ch.din.sig");
    let end = text.rfind("\n}\n").expect("the board closes");
    text.insert_str(end, "\n  net e: push_pull { ch.din.sig }");
    let Err(Failure::User(ds)) = compile(&text) else {
        panic!("a role in two nets must be refused");
    };
    assert_eq!(ds[0].code().to_string(), "C53146");
}

/// A board that places a module whose port has no record, and whose body is therefore read.
const NO_TRANSIENT: &str = "module chan() {\n  port din: Signal.in\n  \
    part c: fx_in;\n  net d_in: push_pull { din.sig, c.i }\n}\n";

#[test]
fn module_port_without_transient_is_read() {
    let text = board("Signal.in", "u1.o, ch.din.sig");
    let start = text.find("module chan").expect("module");
    let end = text.find("board t").expect("board");
    let text = format!("{}{NO_TRANSIENT}\n{}", &text[..start], &text[end..]);
    let c = compile(&text).expect("a port with no record is read and placed");
    assert!(
        c.erc.complete,
        "the instance is expanded: the netlist is complete"
    );
}

#[test]
fn names_are_resolved_in_a_module_no_board_places() {
    let text = "use lib.fx.fx_in;\nmodule spare() {\n  part c: fx_in;\n  net n: push_pull { ghost.x, c.i }\n}\n\n\
         board t rev a {\n  boundary { temp_amb: -20degC..=60degC source \"fixture\" }\n  \
         derating: none;\n  layout: none source \"fixture\";\n  power_mode run;\n}\n";
    assert_eq!(first_code(compile(text)), "R20201");
}
