//! `std.one_shot` instances (cuprite 7.3 CU-B7, decision N14-C139): the structure checks
//! (`C53817`) and the firing rules (`C53816 one_shot_unsafe`: `single_point` from the conduction
//! tracer, `no_fire` and `under_fire` from the inline solve in `one_shot_solve`).

use cuprite_front::{Board, Failure, Inst};

use crate::conduct::{Groups, drivers, element};
use crate::netlist::Pins;
use crate::one_shot_solve::solve;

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
/// (`C53108 module_param_missing`), as is an unknown parameter or one given twice.
fn check_params(inst: &Inst, board: &Board, pins: &Pins) -> Result<(), Failure> {
    if let Some((k, _)) = inst
        .args
        .iter()
        .find(|(k, _)| !PARAMETERS.contains(&k.as_str()))
    {
        let args = [
            ("inst", inst.name.as_str()),
            ("module", "std.one_shot"),
            ("param", k.as_str()),
        ];
        return Err(Failure::user("C53108", &inst.at, &args));
    }
    crate::netlist::twice(inst, "std.one_shot")?;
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

/// The pins that can close `part`'s switched row, traced to driver pins.
fn closing_drivers(
    part: &str,
    pins: &Pins,
    groups: &Groups,
) -> Option<std::collections::BTreeSet<String>> {
    let facet = &pins.parts.get(part)?.facet;
    let el = element(part, facet)?;
    let mut out = std::collections::BTreeSet::new();
    for pin in &el.closers {
        if let Some(i) = groups.index(part, pin) {
            out.extend(drivers(groups, pins, i, (part, pin)));
        }
    }
    Some(out)
}

/// `C53816`: `single_point` first (rule 1), then the solve (rules 2 and 3). The notes name what
/// the solve could not read; they enter `skipped`.
fn check_firing(
    inst: &Inst,
    board: &Board,
    pins: &Pins,
    groups: &Groups,
) -> Result<Vec<String>, Failure> {
    let word = |name: &str| argument(inst, name).first().cloned().unwrap_or_default();
    let (fire, arm, load) = (word("fire"), word("arm"), word("load"));
    let (Some(f), Some(a)) = (
        closing_drivers(&fire, pins, groups),
        closing_drivers(&arm, pins, groups),
    ) else {
        return Ok(vec!["one_shot_elements".to_owned()]);
    };
    if let Some(pin) = f.intersection(&a).next() {
        let what = format!("single_point: driver {pin} can close both fire and arm");
        return Err(Failure::user(
            "C53816",
            &inst.at,
            &[("inst", &inst.name), ("what", &what)],
        ));
    }
    let Some(port) = board.ports.iter().find(|p| p.name == load) else {
        return Ok(Vec::new());
    };
    solve(inst, port, board, [&fire, &arm], pins, groups)
}

/// `C53817 one_shot_row_missing`: an instance with no `require one_shot <inst>` row, and a port
/// of proto `OneShot.out` that is the `load` of no instance.
pub(crate) fn check_one_shots(board: &Board, pins: &Pins) -> Result<Vec<String>, Failure> {
    let shots: Vec<&Inst> = board
        .insts
        .iter()
        .filter(|i| i.pattern == "one_shot")
        .collect();
    for inst in &shots {
        check_params(inst, board, pins)?;
        if !board.one_shot_rows.contains(&inst.name) {
            let n = &inst.name;
            let what = format!(
                "`std.one_shot` instance `{n}` has no `require one_shot {n}` row; add \
                 `require one_shot {n}: interlocked({n}) source(..) proved_by ..`"
            );
            return Err(Failure::user("C53817", &inst.at, &[("what", &what)]));
        }
    }
    for p in board.ports.iter().filter(|p| p.proto == "OneShot.out") {
        if !shots
            .iter()
            .any(|i| argument(i, "load") == [p.name.clone()])
        {
            let what = format!(
                "port `{}` of proto `OneShot.out` is the `load` of no `std.one_shot` instance; \
                 add the `inst` line",
                p.name
            );
            return Err(Failure::user("C53817", &p.at, &[("what", &what)]));
        }
    }
    let groups = Groups::new(board);
    let mut notes = Vec::new();
    for inst in &shots {
        notes.extend(check_firing(inst, board, pins, &groups)?);
    }
    Ok(notes)
}
