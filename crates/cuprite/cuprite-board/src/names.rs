//! Names, pins and instances (cuprite 7.3, decisions N14-M243 to N14-M247): `C53126
//! block_name_taken`, `C53146 pin_in_two_nets`, `C53131 module_recursive`, `C53135
//! reach_into_block` and the arguments of an instance, `C53108 module_param_missing`.
//!
//! These read the source as written, before the netlist is built, so a refusal names the
//! lines the author wrote.

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Failure, Member, Module, ModuleInst, Pos};

use crate::netlist::{Pins, unresolved};

/// The lines (as text) of a place.
fn line(at: &Pos) -> String {
    at.line.to_string()
}

/// `C53126`: every parameter, port, part, net, rail, reference and instance of one scope has
/// its own name. `scope` is the board or module name; `params` are a module's parameters.
fn check_scope_names(board: &Board, scope: &str, params: &[(&str, &Pos)]) -> Result<(), Failure> {
    let mut named: Vec<(&str, &Pos)> = params.to_vec();
    macro_rules! add {
        ($($kind:ident),*) => {
            $(named.extend(board.$kind.iter().map(|x| (x.name.as_str(), &x.at)));)*
        };
    }
    add!(parts, ports, nets, rails, refs, insts, module_insts);
    named.sort_by_key(|(_, at)| (at.line, at.col));
    let mut first: BTreeMap<&str, &Pos> = BTreeMap::new();
    for (name, at) in named {
        if let Some(was) = first.get(name) {
            let (la, lb) = (line(was), line(at));
            let args = [
                ("a", la.as_str()),
                ("b", lb.as_str()),
                ("scope", scope),
                ("name", name),
            ];
            return Err(Failure::user("C53126", at, &args));
        }
        first.insert(name, at);
    }
    Ok(())
}

/// The arguments of `inst` against its module: every parameter once (`C53108`).
fn check_args(inst: &ModuleInst, modules: &[Module]) -> Result<(), Failure> {
    let Some(m) = modules.iter().find(|m| m.name == inst.module) else {
        return Err(unresolved(&inst.module, &inst.at));
    };
    let refuse = |param: &str| {
        let args = [
            ("inst", inst.name.as_str()),
            ("module", inst.module.as_str()),
            ("param", param),
        ];
        Failure::user("C53108", &inst.at, &args)
    };
    if let Some(param) = m.params.iter().find(|p| !inst.args.contains(p)) {
        return Err(refuse(param));
    }
    if let Some(arg) = inst.args.iter().find(|a| !m.params.contains(a)) {
        return Err(refuse(arg));
    }
    let mut seen = BTreeSet::new();
    match inst.args.iter().find(|a| !seen.insert(a.as_str())) {
        Some(arg) => Err(refuse(arg)),
        None => Ok(()),
    }
}

/// The modules a module places, by name, in source order.
fn places(m: &Module) -> Vec<&str> {
    m.body.as_ref().map_or_else(Vec::new, |b| {
        b.module_insts.iter().map(|i| i.module.as_str()).collect()
    })
}

/// The modules from `from` on a path that returns to `target`, the first step first.
fn way_back<'a>(
    modules: &'a [Module],
    from: &'a str,
    target: &str,
    seen: &mut BTreeSet<&'a str>,
) -> Option<Vec<&'a str>> {
    if !seen.insert(from) {
        return None;
    }
    let m = modules.iter().find(|m| m.name == from)?;
    for next in places(m) {
        if next == target {
            return Some(vec![from]);
        }
        if let Some(mut rest) = way_back(modules, next, target, seen) {
            rest.insert(0, from);
            return Some(rest);
        }
    }
    None
}

/// `C53131`: a module that places itself, directly or through others.
fn check_recursion(modules: &[Module]) -> Result<(), Failure> {
    for m in modules {
        let Some(first) = places(m).into_iter().find(|next| {
            *next == m.name || way_back(modules, next, &m.name, &mut BTreeSet::new()).is_some()
        }) else {
            continue;
        };
        let args = [("a", m.name.as_str()), ("b", first)];
        return Err(Failure::user("C53131", &m.at, &args));
    }
    Ok(())
}

/// The members of every net, rail and reference of `board`, with the name of the list.
fn lists(board: &Board) -> Vec<(&str, Vec<&Member>)> {
    let mut out: Vec<(&str, Vec<&Member>)> = Vec::new();
    out.extend(
        board
            .nets
            .iter()
            .map(|n| (n.name.as_str(), n.members.iter().collect())),
    );
    out.extend(
        board
            .rails
            .iter()
            .map(|r| (r.name.as_str(), r.pins().collect())),
    );
    out.extend(
        board
            .refs
            .iter()
            .map(|r| (r.name.as_str(), r.members.iter().collect())),
    );
    out.extend(board.unused.iter().filter_map(|u| match u {
        cuprite_front::Unused::Nc(ms) => Some(("nc", ms.iter().collect())),
        cuprite_front::Unused::Mode { .. } => None,
    }));
    out
}

/// The ports of a module body whose proto lists its roles (7.6), with those roles, in source
/// order; a port of any other proto is left out (fail closed: its roles are not read).
pub(crate) fn port_roles(body: &Board) -> Vec<(&str, &'static [&'static str])> {
    body.ports
        .iter()
        .filter_map(|p| {
            Some((
                p.name.as_str(),
                crate::unconnected::required_roles(&p.proto)?,
            ))
        })
        .collect()
}

/// `C53135`: a member that names an instance and then a word that is no port of it.
fn check_reach(board: &Board, modules: &[Module]) -> Result<(), Failure> {
    for (list, members) in lists(board) {
        for m in members {
            let Some(inst) = board.module_insts.iter().find(|i| i.name == m.part) else {
                continue;
            };
            let Some(body) = modules
                .iter()
                .find(|x| x.name == inst.module)
                .and_then(|x| x.body.as_ref())
            else {
                let what = format!(
                    "a member `{}.{}` of an instance of a module with no readable body",
                    m.part, m.pin
                );
                return Err(Failure::not_built(what, &m.at));
            };
            let word = m.pin.split('.').next().unwrap_or_default();
            // a port `on` a connector is no port of its instance (7.3, decision N14-M255)
            let own = |p: &&cuprite_front::Port| p.name == word && p.on.is_empty();
            if !body.ports.iter().any(|p| own(&p)) {
                let path = format!("{}.{}", m.part, m.pin);
                let usable: Vec<&str> = body
                    .ports
                    .iter()
                    .filter(|p| p.on.is_empty())
                    .map(|p| p.name.as_str())
                    .collect();
                let ports = if usable.is_empty() {
                    "no ports".to_owned()
                } else {
                    usable.join(", ")
                };
                let args = [
                    ("net", list),
                    ("path", path.as_str()),
                    ("inst", inst.name.as_str()),
                    ("ports", ports.as_str()),
                ];
                return Err(Failure::user("C53135", &m.at, &args));
            }
            let listed = port_roles(body).into_iter().find(|(p, _)| *p == word);
            let optional = body
                .ports
                .iter()
                .find(|p| p.name == word)
                .map_or(&[][..], |p| crate::unconnected::optional_roles(&p.proto));
            let Some((_, roles)) = listed else {
                let what = format!(
                    "the member `{}.{}` of a module instance: not one role of a port of a listed proto",
                    m.part, m.pin
                );
                return Err(Failure::not_built(what, &m.at));
            };
            let Some((_, role)) = m.pin.split_once('.') else {
                let member = format!("{}.{}", m.part, m.pin);
                let roles = roles.join(", ");
                let args = [("member", member.as_str()), ("roles", roles.as_str())];
                return Err(Failure::user("C50104", &m.at, &args));
            };
            if !roles.contains(&role) && !optional.contains(&role) {
                return Err(unresolved(&format!("{}.{}", m.part, m.pin), &m.at));
            }
        }
    }
    Ok(())
}

/// The names, instances and modules of the file, before the netlist is built.
///
/// # Errors
/// `C53126`, `C53108`, `C53131` and `C53135`; [`Failure::NotBuilt`] for a member of an instance
/// that is not one role of a port of a listed proto.
pub(crate) fn check_names(board: &Board) -> Result<(), Failure> {
    check_scope_names(board, &board.name, &[])?;
    for m in &board.modules {
        let Some(body) = &m.body else {
            continue;
        };
        let params: Vec<(&str, &Pos)> = m
            .params
            .iter()
            .map(String::as_str)
            .zip(&m.param_at)
            .collect();
        check_scope_names(body, &m.name, &params)?;
        for inst in &body.module_insts {
            check_args(inst, &board.modules)?;
        }
    }
    check_recursion(&board.modules)?;
    for inst in &board.module_insts {
        check_args(inst, &board.modules)?;
    }
    check_reach(board, &board.modules)?;
    for m in &board.modules {
        if let Some(body) = &m.body {
            check_reach(body, &board.modules)?;
        }
    }
    Ok(())
}

/// `C53146`: a pin stands in at most one net, rail or reference of the board. Written twice in
/// the same one it counts once.
pub(crate) fn check_pins(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let mut all: Vec<(&str, &Member)> = Vec::new();
    for (list, members) in lists(board) {
        all.extend(members.into_iter().map(|m| (list, m)));
    }
    all.sort_by_key(|(_, m)| (m.at.line, m.at.col));
    let mut first: BTreeMap<(String, String), (&str, &Pos)> = BTreeMap::new();
    for (list, m) in all {
        let key = match pins.physical(m) {
            Ok((part, pin)) if !part.is_empty() => (part, pin),
            _ => (m.part.clone(), m.pin.clone()),
        };
        match first.get(&key) {
            Some((was, _)) if *was == list => {}
            Some((was, was_at)) => {
                let pin = format!("{}.{}", m.part, m.pin);
                let (a, b) = (line(was_at), line(&m.at));
                let args = [
                    ("pin", pin.as_str()),
                    ("net a", *was),
                    ("net b", list),
                    ("line a", a.as_str()),
                    ("line b", b.as_str()),
                ];
                return Err(Failure::user("C53146", &m.at, &args));
            }
            None => {
                first.insert(key, (list, &m.at));
            }
        }
    }
    Ok(())
}
