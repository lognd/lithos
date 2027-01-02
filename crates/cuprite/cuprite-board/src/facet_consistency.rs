//! E13 `C51301 part_facts_differ`, the cross-facet half (cuprite 7.5 E13, 7.3b, decision N14-L591):
//! the facets one identity is loaded with agree on pin set and package.
//!
//! `any_of` alternates are compared where a part resolves (`netlist.rs`). This pass compares
//! the other case: one identity (`<package>.<name>`) loaded with more than one facet, which
//! `find` would answer by the first and hide the rest. Only the identities the board uses are
//! compared; the firmware pin set is a `join:` name `cup` cannot clear (E13 stays unchecked).

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Facet, Failure};

use crate::netlist::Pins;

/// The identity paths a resolved part names: the members of an `any_of`, the family of a
/// connector `(n)` count, the facet of a `<facet>.<gender>`.
fn identities(resolved: &str) -> Vec<String> {
    let inner = resolved
        .strip_prefix("any_of(")
        .and_then(|r| r.strip_suffix(')'))
        .unwrap_or(resolved);
    inner
        .split(", ")
        .map(|id| id.split('(').next().unwrap_or(id).to_owned())
        .collect()
}

/// The facets named `name` in package `package`, or in the package of `<family>.<gender>`.
fn loaded<'a>(path: &str, packages: &'a BTreeMap<&str, Vec<Facet>>) -> Vec<&'a Facet> {
    let Some((name, package)) = path.rsplit_once('.').map(|(p, n)| (n, p)) else {
        return Vec::new();
    };
    let direct = |package: &str, name: &str| -> Vec<&'a Facet> {
        packages
            .get(package)
            .map(|fs| fs.iter().filter(|f| f.name == name).collect())
            .unwrap_or_default()
    };
    let found = direct(package, name);
    if !found.is_empty() {
        return found;
    }
    match package.rsplit_once('.') {
        Some((p, family)) => direct(p, family)
            .into_iter()
            .filter(|f| f.genders.iter().any(|g| g == name))
            .collect(),
        None => Vec::new(),
    }
}

/// What the two facets of one identity disagree on, if anything. The pin set is a set (the
/// order the file writes the pins in is no fact); the package strings compare as written
/// (`std.tables.package` aliases have no reader yet).
fn disagree(a: &Facet, b: &Facet) -> Option<&'static str> {
    if a.package != b.package {
        return Some("package");
    }
    let set = |f: &Facet| f.pins.iter().cloned().collect::<BTreeSet<_>>();
    (set(a) != set(b)).then_some("pin set")
}

/// Refuse a used identity whose loaded facets disagree (`C51301 part_facts_differ`, at the part).
///
/// # Errors
/// [`Failure::User`] `C51301` at the first part that names such an identity.
pub(crate) fn check_facet_consistency(
    board: &Board,
    pins: &Pins,
    packages: &BTreeMap<&str, Vec<Facet>>,
) -> Result<(), Failure> {
    for part in &board.parts {
        let resolved = pins
            .parts
            .get(&part.name)
            .or_else(|| pins.parts.get(&format!("{}[0]", part.name)));
        let Some(resolved) = resolved else {
            continue;
        };
        for id in identities(&resolved.identity) {
            let facets = loaded(&id, packages);
            let Some((first, rest)) = facets.split_first() else {
                continue;
            };
            if let Some(what) = rest.iter().find_map(|f| disagree(first, f)) {
                let args = [("id", id.as_str()), ("what", what)];
                return Err(Failure::user("C51301", &part.name_at, &args));
            }
        }
    }
    Ok(())
}
