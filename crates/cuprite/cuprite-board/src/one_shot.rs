//! `std.one_shot` instances (cuprite 7.3 CU-B7, decision N14-C139): the structure checks that
//! need no solve. The firing rules (`C53816 one_shot_unsafe`) are not checked here.

use cuprite_front::{Board, Failure, Inst};

use crate::netlist::Pins;

/// The parameters of `std.one_shot`; every one must be written.
const PARAMETERS: [&str; 4] = ["load", "fire", "arm", "sense"];

/// The words of one argument of an instance.
fn argument<'a>(inst: &'a Inst, name: &str) -> &'a [String] {
    inst.args
        .iter()
        .find(|(k, _)| k == name)
        .map_or(&[], |(_, v)| v)
}

/// Every parameter is written and the `load` is a port, `fire` and `arm` placed parts
/// (`C53108 module_param_missing`); an unknown parameter is not built.
fn check_params(inst: &Inst, board: &Board, pins: &Pins) -> Result<(), Failure> {
    if let Some((k, _)) = inst
        .args
        .iter()
        .find(|(k, _)| !PARAMETERS.contains(&k.as_str()))
    {
        let what = format!("parameter `{k}` of `std.one_shot`");
        return Err(Failure::not_built(what, &inst.at));
    }
    for name in PARAMETERS {
        let words = argument(inst, name);
        let placed = match name {
            "load" => words
                .iter()
                .all(|w| board.ports.iter().any(|p| p.name == *w)),
            "fire" | "arm" => words.iter().all(|w| pins.parts.contains_key(w)),
            _ => true,
        };
        if words.is_empty() || !placed {
            let args = [
                ("inst", inst.name.as_str()),
                ("module", "std.one_shot"),
                ("param", name),
            ];
            return Err(Failure::user("C53108", &inst.at, &args));
        }
    }
    Ok(())
}

/// `C53817 one_shot_row_missing`: an instance with no `require one_shot <inst>` row, and a port
/// of proto `OneShot.out` that is the `load` of no instance.
pub(crate) fn check_one_shots(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let shots: Vec<&Inst> = board
        .insts
        .iter()
        .filter(|i| i.pattern == "one_shot")
        .collect();
    for inst in &shots {
        check_params(inst, board, pins)?;
        if !board.one_shot_rows.contains(&inst.name) {
            return Err(Failure::user("C53817", &inst.at, &[("inst", &inst.name)]));
        }
    }
    for p in board.ports.iter().filter(|p| p.proto == "OneShot.out") {
        if !shots
            .iter()
            .any(|i| argument(i, "load") == [p.name.clone()])
        {
            return Err(Failure::user("C53817", &p.at, &[("port", &p.name)]));
        }
    }
    Ok(())
}
