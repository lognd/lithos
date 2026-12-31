//! What a module may hold and name (cuprite 7.3 "Names, pins and instances" and "What a module
//! may hold", decisions N14-M254 to N14-M257): every module of the file is read, placed or not.
//!
//! - `C53137 board_only_entry_in_module`: an entry that speaks of the whole board;
//! - `C53141 suffix_on_port_role`: `as`, `pull` or `active_low` behind a role of a port;
//! - `C53117 boot_incomplete` (`given_twice`): two records for one part, however written;
//! - `R20201 name_unresolved`: a member, a testpoint net, a `require` name or a `when` that
//!   names nothing of its scope (a `when` names an axis of the board, at the `inst` line).
//!
//! Not read: the role of a module port whose proto is a shipped one (its optional roles are not
//! listed), and the pins of a part whose facet does not resolve.

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Facet, Failure, Member, Module, ModuleInst, Pos};

use crate::netlist::{resolve, unresolved};

/// The first of `found` by place.
fn earliest(found: Vec<(Pos, Failure)>) -> Result<(), Failure> {
    match found.into_iter().min_by_key(|(at, _)| (at.line, at.col)) {
        Some((_, failure)) => Err(failure),
        None => Ok(()),
    }
}

/// `R20201` for a name of a module, with the module in its words.
fn unresolved_in(name: &str, at: &Pos, module: &str) -> Failure {
    unresolved(&format!("{name}` in module `{module}"), at)
}

/// Every member of every net, rail and reference of `body`.
fn members(body: &Board) -> impl Iterator<Item = &Member> {
    let nets = body.nets.iter().flat_map(|n| n.members.iter());
    let rails = body.rails.iter().flat_map(cuprite_front::Rail::pins);
    let refs = body.refs.iter().flat_map(|r| r.members.iter());
    let nc = body.unused.iter().flat_map(|u| match u {
        cuprite_front::Unused::Nc(ms) => ms.iter(),
        cuprite_front::Unused::Mode { .. } => [].iter(),
    });
    nets.chain(rails).chain(refs).chain(nc)
}

/// The name of a part reference without its `[index]`.
fn head(name: &str) -> &str {
    name.split('[').next().unwrap_or(name)
}

/// `C53137`: an entry of a module body that only the board may hold.
fn board_only(m: &Module, body: &Board) -> Vec<(Pos, Failure)> {
    let mut found: Vec<(String, &Pos)> = Vec::new();
    found.extend(body.board_only.iter().map(|(w, at)| (w.clone(), at)));
    found.extend(body.axes.iter().map(|a| ("axis".to_string(), &a.at)));
    found.extend(
        body.refs
            .iter()
            .filter(|r| matches!(r.kind.as_str(), "chassis" | "pe" | "shield"))
            .map(|r| (format!("ref {}", r.kind), &r.at)),
    );
    found
        .into_iter()
        .map(|(entry, at)| {
            let args = [("entry", entry.as_str()), ("module", m.name.as_str())];
            (at.clone(), Failure::user("C53137", at, &args))
        })
        .collect()
}

/// `C53141`: a suffix behind a role of an instance port, or of a port of the scope.
fn suffixes(scope: &str, board: &Board, ports: bool) -> Vec<(Pos, Failure)> {
    let mut out = Vec::new();
    for m in members(board) {
        let Some((suffix, at)) = &m.suffix else {
            continue;
        };
        let name = head(&m.part);
        let on_inst = board.module_insts.iter().any(|i| i.name == name);
        let on_port = ports && board.ports.iter().any(|p| p.name == name);
        if on_inst || on_port {
            let role = format!("{}.{}", m.part, m.pin);
            let args = [
                ("role", role.as_str()),
                ("suffix", suffix.as_str()),
                ("module", scope),
            ];
            out.push((at.clone(), Failure::user("C53141", at, &args)));
        }
    }
    out
}

/// The roles a proto written in the file lists.
fn file_roles<'a>(file: &'a Board, proto: &str) -> Option<Vec<&'a str>> {
    let decl = file.protos.iter().find(|p| p.name == proto)?;
    Some(decl.roles.iter().map(|r| r.name.as_str()).collect())
}

/// The facet of part `name` of `body`, when it resolves and states its pins.
fn facet_of(
    name: &str,
    body: &Board,
    file: &Board,
    facets: &BTreeMap<&str, Vec<Facet>>,
) -> Option<std::rc::Rc<Facet>> {
    let part = body.parts.iter().find(|p| p.name == head(name))?;
    let resolved = resolve(part, file, facets).ok()?;
    (resolved.generic.is_none() && !resolved.facet.pins.is_empty()).then_some(resolved.facet)
}

/// Every name a module body declares or aliases.
fn own_names<'a>(body: &'a Board, file: &'a Board) -> BTreeSet<&'a str> {
    let lists: [Vec<&str>; 5] = [
        body.parts.iter().map(|p| p.name.as_str()).collect(),
        body.ports.iter().map(|p| p.name.as_str()).collect(),
        body.insts.iter().map(|i| i.name.as_str()).collect(),
        body.module_insts.iter().map(|i| i.name.as_str()).collect(),
        file.uses
            .iter()
            .chain(&body.uses)
            .map(|(a, _)| a.as_str())
            .collect(),
    ];
    lists.into_iter().flatten().collect()
}

/// `R20201` for the members, testpoint nets, boot parts and `require` names of one module body.
fn names(
    m: &Module,
    body: &Board,
    file: &Board,
    facets: &BTreeMap<&str, Vec<Facet>>,
) -> Vec<(Pos, Failure)> {
    let own = own_names(body, file);
    let mut out = Vec::new();
    for mem in members(body) {
        let name = head(&mem.part);
        if !own.contains(name) {
            out.push((mem.at.clone(), unresolved_in(name, &mem.at, &m.name)));
            continue;
        }
        if let Some(facet) = facet_of(name, body, file, facets)
            && !facet.pins.contains(&mem.pin)
        {
            let what = format!("{}.{}", mem.part, mem.pin);
            out.push((mem.at.clone(), unresolved_in(&what, &mem.at, &m.name)));
        }
        let Some(port) = body.ports.iter().find(|p| p.name == name) else {
            continue;
        };
        if let Some(roles) = file_roles(file, &port.proto)
            && port.on.is_empty()
            && !roles.contains(&mem.pin.as_str())
        {
            let what = format!("{}.{}", mem.part, mem.pin);
            out.push((mem.at.clone(), unresolved_in(&what, &mem.at, &m.name)));
        }
    }
    let nets: BTreeSet<&str> = body
        .nets
        .iter()
        .map(|n| n.name.as_str())
        .chain(body.rails.iter().map(|r| r.name.as_str()))
        .chain(body.refs.iter().map(|r| r.name.as_str()))
        .chain(body.buses.iter().map(|b| b.name.as_str()))
        .collect();
    for t in &body.testpoint_rows {
        let (Some(net), Some(at)) = (&t.net, &t.net_at) else {
            continue;
        };
        let root = net.split('.').next().unwrap_or(net);
        if !nets.contains(net.as_str()) && !own.contains(root) {
            out.push((at.clone(), unresolved_in(net, at, &m.name)));
        }
    }
    for b in &body.boot {
        let root = b.part.split('.').next().unwrap_or(&b.part);
        if !own.contains(head(root)) {
            out.push((b.at.clone(), unresolved_in(&b.part, &b.at, &m.name)));
        }
    }
    let mut known = crate::rows::declared(body);
    known.extend(own.iter().copied());
    for row in &body.rows {
        for (name, at) in row.subject.iter().chain(row.names.iter()) {
            if !known.contains(name.as_str()) {
                out.push((at.clone(), unresolved_in(name, at, &m.name)));
            }
        }
    }
    out
}

/// The `when <axis>.<point>` words of the parts of an instance's module, and of the modules it
/// places, each with its module's name.
fn whens<'a>(inst: &ModuleInst, file: &'a Board, out: &mut Vec<(&'a str, &'a str)>) {
    let Some(m) = file.modules.iter().find(|m| m.name == inst.module) else {
        return;
    };
    let Some(body) = &m.body else {
        return;
    };
    out.extend(
        body.parts
            .iter()
            .filter_map(|p| p.when.as_ref())
            .map(|(w, _)| (w.as_str(), m.name.as_str())),
    );
    for next in &body.module_insts {
        whens(next, file, out);
    }
}

/// `R20201` at the `inst` line: a `when` of a placed module that names an axis the board lacks.
fn axes(file: &Board) -> Vec<(Pos, Failure)> {
    let mut out = Vec::new();
    for inst in &file.module_insts {
        let mut found = Vec::new();
        whens(inst, file, &mut found);
        for (word, module) in found {
            let (axis, point) = word.split_once('.').unwrap_or((word, ""));
            let known = file
                .axes
                .iter()
                .any(|a| a.name == axis && a.points.iter().any(|p| p == point));
            if !known {
                let name = format!("{word}` of module `{module}");
                out.push((inst.at.clone(), unresolved(&name, &inst.at)));
            }
        }
    }
    out
}

/// The key of every `boot` record, as the board names its part (`m.u3`), with where it is written.
/// A record of a module stands for each placement of it.
fn boots(
    scope: &Board,
    file: &Board,
    prefix: &str,
    outer: Option<&Pos>,
    seen: &mut BTreeMap<String, (Pos, bool)>,
) -> Result<(), Failure> {
    for b in &scope.boot {
        let key = format!("{prefix}{}", b.part);
        if let Some((was, top)) = seen.get(&key) {
            let at = if *top { was } else { &b.at };
            let what = format!("given_twice {key}");
            return Err(Failure::user("C53117", at, &[("what", &what)]));
        }
        seen.insert(key, (outer.unwrap_or(&b.at).clone(), outer.is_none()));
    }
    for inst in &scope.module_insts {
        let body = file
            .modules
            .iter()
            .find(|m| m.name == inst.module)
            .and_then(|m| m.body.as_ref());
        if let Some(body) = body {
            let next = format!("{prefix}{}.", inst.name);
            boots(body, file, &next, Some(outer.unwrap_or(&inst.at)), seen)?;
        }
    }
    Ok(())
}

/// What each module of the file may hold and name.
///
/// # Errors
/// `C53137`, `C53141`, `C53117` and `R20201`, the first by place of those found.
pub(crate) fn check(file: &Board, facets: &BTreeMap<&str, Vec<Facet>>) -> Result<(), Failure> {
    if let Some((_, at)) = file.parts.iter().find_map(|p| p.when.clone()) {
        return Err(Failure::not_built("`when` on a part of the board", &at));
    }
    earliest(entries(file))?;
    boots(file, file, "", None, &mut BTreeMap::new())?;
    earliest(named(file, facets))
}

/// `C53137` and `C53141` of the board and of every module body read.
fn entries(file: &Board) -> Vec<(Pos, Failure)> {
    let mut found = suffixes(&file.name, file, false);
    for m in &file.modules {
        let Some(body) = &m.body else {
            continue;
        };
        found.extend(board_only(m, body));
        found.extend(suffixes(&m.name, body, true));
    }
    found
}

/// `R20201` of every module body read, and of the axes the placed modules name.
fn named(file: &Board, facets: &BTreeMap<&str, Vec<Facet>>) -> Vec<(Pos, Failure)> {
    let mut found = Vec::new();
    for m in &file.modules {
        if let Some(body) = &m.body {
            found.extend(names(m, body, file, facets));
        }
    }
    found.extend(axes(file));
    found
}
