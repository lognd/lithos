//! The layout comparison (cuprite 7.20): a `.kicad_pcb` file against the board's layout view.

use std::collections::{BTreeMap, BTreeSet};

use cuprite_board::{Component, Layout};
use cuprite_front::{Failure, Pos};

use crate::sexpr::{Node, parse};
use crate::uuid::v5_url;

/// The file versions read: (version number, KiCad series).
const VERSIONS: [(u64, &str); 3] = [
    (20_240_108, "8.0"),
    (20_241_229, "9.0"),
    (20_260_206, "10.0"),
];

/// What a clean comparison found besides agreement.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Footprints that match no part and are not differences (`board_only`, an unfitted option,
    /// or marked `dnp`).
    pub listed: Vec<String>,
    /// What this comparison does not read, each named.
    pub not_compared: Vec<String>,
}

/// One footprint of the layout.
struct Footprint {
    id: String,
    reference: String,
    uuid: Option<String>,
    lithos_path: Option<String>,
    attrs: Vec<String>,
    /// (pad, net name); an unconnected pad has an empty net.
    pads: Vec<(String, String)>,
}

fn property<'a>(fp: &'a Node, name: &str) -> Option<&'a str> {
    fp.children("property")
        .find(|p| p.items().get(1).and_then(Node::atom) == Some(name))
        .and_then(|p| p.items().get(2))
        .and_then(Node::atom)
}

fn footprints(root: &Node) -> Vec<Footprint> {
    root.children("footprint")
        .map(|fp| {
            let id = fp
                .items()
                .get(1)
                .and_then(Node::atom)
                .unwrap_or("")
                .to_owned();
            let uuid = fp
                .field("path")
                .and_then(|p| p.rsplit('/').next())
                .filter(|u| !u.is_empty())
                .map(str::to_owned);
            let attrs = fp
                .children("attr")
                .flat_map(|a| a.items().iter().skip(1))
                .filter_map(Node::atom)
                .map(str::to_owned)
                .collect();
            let pads = fp
                .children("pad")
                .map(|p| {
                    let pad = p
                        .items()
                        .get(1)
                        .and_then(Node::atom)
                        .unwrap_or("")
                        .to_owned();
                    // 8.0 and 9.0 write `(net <code> "<name>")`, 10.0 writes `(net "<name>")`.
                    let net = p
                        .children("net")
                        .next()
                        .and_then(|n| n.items().last())
                        .and_then(Node::atom)
                        .filter(|_| {
                            p.children("net")
                                .next()
                                .is_some_and(|n| n.items().len() > 1)
                        })
                        .unwrap_or("")
                        .to_owned();
                    (pad, net)
                })
                .collect();
            Footprint {
                id,
                reference: property(fp, "Reference").unwrap_or("").to_owned(),
                uuid,
                lithos_path: property(fp, "lithos.path").map(str::to_owned),
                attrs,
                pads,
            }
        })
        .collect()
}

fn set_text(set: &BTreeSet<(String, String)>) -> String {
    let items: Vec<String> = set.iter().map(|(p, pad)| format!("{p}.{pad}")).collect();
    format!("[{}]", items.join(", "))
}

/// The footprint a component matches: path uuid, then `lithos.path`, then the reference.
fn matched<'a>(c: &Component, board: &str, fps: &'a [Footprint], uuid: &str) -> Vec<&'a Footprint> {
    let _ = board;
    let by = |f: &dyn Fn(&Footprint) -> bool| -> Vec<&'a Footprint> {
        fps.iter().filter(|x| f(x)).collect()
    };
    let hit = by(&|f| f.uuid.as_deref() == Some(uuid));
    if !hit.is_empty() {
        return hit;
    }
    let hit = by(&|f| f.lithos_path.as_deref() == Some(c.path.as_str()));
    if !hit.is_empty() {
        return hit;
    }
    by(&|f| f.uuid.is_none() && f.lithos_path.is_none() && f.reference == c.reference)
}

/// Compare `text` (the `.kicad_pcb` file named `layout.file`) with the board's layout view.
///
/// # Errors
/// `C53605 layout_format_unsupported` for a file version outside the table;
/// `C53603 layout_netlist_mismatch` for any difference (one diagnostic, every difference in
/// its `what`); [`Failure::NotBuilt`] for a file that is not one s-expression.
pub fn compare(layout: &Layout, text: &str) -> Result<Outcome, Failure> {
    let at: &Pos = &layout.at;
    let root = parse(text)
        .map_err(|e| Failure::not_built(format!("a layout file that is not readable ({e})"), at))?;
    if root.head() != Some("kicad_pcb") {
        return Err(Failure::not_built(
            "a layout file that is not a `kicad_pcb`",
            at,
        ));
    }
    let version = root.field("version").and_then(|v| v.parse::<u64>().ok());
    if !version.is_some_and(|v| VERSIONS.iter().any(|(n, _)| *n == v)) {
        let covered: Vec<String> = VERSIONS.iter().map(|(n, s)| format!("{n} ({s})")).collect();
        let n = root.field("version").unwrap_or("none");
        return Err(Failure::user(
            "C53605",
            at,
            &[
                ("file", &layout.file),
                ("N", n),
                ("versions", &covered.join(", ")),
            ],
        ));
    }
    let fps = footprints(&root);
    let mut issues: Vec<String> = Vec::new();
    let mut out = Outcome::default();
    let mut owner: BTreeMap<String, &Footprint> = BTreeMap::new();
    let mut claimed: BTreeSet<*const Footprint> = BTreeSet::new();
    let mut duplicate = false;
    for c in &layout.components {
        let uuid = v5_url(&format!("cuprite:{}/{}", layout.board, c.path));
        let hits = matched(c, &layout.board, &fps, &uuid);
        for h in &hits {
            claimed.insert(std::ptr::from_ref(*h));
        }
        match hits.as_slice() {
            [] => issues.push(format!("part `{}` has no footprint", c.path)),
            [one] => {
                owner.insert(c.path.clone(), one);
            }
            many => {
                duplicate = true;
                let refs: Vec<&str> = many.iter().map(|f| f.reference.as_str()).collect();
                issues.push(format!(
                    "footprints `{}` both match `{}`: duplicate",
                    refs.join("`, `"),
                    c.path
                ));
            }
        }
    }
    for f in &fps {
        if claimed.contains(&std::ptr::from_ref(f)) {
            continue;
        }
        let unfitted = f.attrs.iter().any(|a| a == "board_only" || a == "dnp")
            || property_is_unfitted(&root, f);
        if unfitted {
            out.listed.push(format!(
                "footprint {} ({}) matches no part",
                f.reference, f.id
            ));
        } else {
            issues.push(format!("footprint `{}` has no part", f.reference));
        }
    }
    for c in &layout.components {
        if let Some(f) = owner.get(&c.path) {
            component_issues(c, f, &mut issues);
        }
    }
    if !duplicate {
        connectivity(layout, &owner, &mut issues);
    }
    out.not_compared = vec![
        "positions and the Edge.Cuts outline (C53604 mech_layout_mismatch)".to_owned(),
        "variants and build axes".to_owned(),
        "net names".to_owned(),
        "the footprint of a generic part or a testpoint (the tables are not shipped)".to_owned(),
        "the lock file reference map".to_owned(),
    ];
    if issues.is_empty() {
        return Ok(out);
    }
    Err(Failure::user(
        "C53603",
        at,
        &[("file", &layout.file), ("what", &issues.join("; "))],
    ))
}

/// The differences of one matched footprint from its component.
fn component_issues(c: &Component, f: &Footprint, issues: &mut Vec<String>) {
    if f.reference != c.reference {
        issues.push(format!(
            "the footprint of `{}` carries the reference `{}` where the reference map says `{}`: reference",
            c.path, f.reference, c.reference
        ));
    }
    for a in &f.attrs {
        if matches!(
            a.as_str(),
            "dnp" | "exclude_from_bom" | "exclude_from_pos_files"
        ) {
            issues.push(format!(
                "footprint `{}` of `{}` is marked `{a}`: not_fitted",
                f.reference, c.path
            ));
        }
    }
    if !c.footprints.is_empty() && !c.footprints.contains(&f.id) {
        issues.push(format!(
            "`{}` places `{}` where its facet names `{}`",
            c.path,
            f.id,
            c.footprints.join("` or `")
        ));
    }
    if !c.pads.is_empty() {
        let have: BTreeSet<&str> = f
            .pads
            .iter()
            .map(|(p, _)| p.as_str())
            .filter(|p| !c.mech_pads.iter().any(|m| m == p))
            .collect();
        let want: BTreeSet<&str> = c.pads.iter().map(String::as_str).collect();
        for p in want.difference(&have) {
            issues.push(format!(
                "pad `{p}` of `{}` is missing in the layout",
                c.path
            ));
        }
        for p in have.difference(&want) {
            issues.push(format!("pad `{p}` of `{}` is not in the facet", c.path));
        }
    }
}

fn property_is_unfitted(root: &Node, f: &Footprint) -> bool {
    root.children("footprint")
        .find(|n| property(n, "Reference") == Some(f.reference.as_str()))
        .is_some_and(|n| property(n, "lithos.unfitted_option").is_some())
}

/// Connectivity, as partitions of pads: net names are not compared.
fn connectivity(layout: &Layout, owner: &BTreeMap<String, &Footprint>, issues: &mut Vec<String>) {
    type Pads = BTreeSet<(String, String)>;
    let mech: BTreeSet<(&str, &str)> = layout
        .components
        .iter()
        .flat_map(|c| {
            c.mech_pads
                .iter()
                .map(move |p| (c.path.as_str(), p.as_str()))
        })
        .collect();
    let keep = |set: &Pads| -> Pads {
        set.iter()
            .filter(|(p, pad)| owner.contains_key(p) && !mech.contains(&(p.as_str(), pad.as_str())))
            .cloned()
            .collect()
    };
    let mut kicad: BTreeMap<String, Pads> = BTreeMap::new();
    for (path, f) in owner {
        for (pad, net) in &f.pads {
            if !net.is_empty() && !mech.contains(&(path.as_str(), pad.as_str())) {
                kicad
                    .entry(net.clone())
                    .or_default()
                    .insert((path.clone(), pad.clone()));
            }
        }
    }
    let kicad_sets: Vec<(&String, &Pads)> = kicad.iter().filter(|(_, s)| s.len() >= 2).collect();
    let ours: Vec<(&str, Pads)> = layout
        .nets
        .iter()
        .map(|n| (n.name.as_str(), keep(&n.pads)))
        .filter(|(_, s)| s.len() >= 2)
        .collect();
    let overlap = |a: &Pads, b: &Pads| a.intersection(b).count();
    for (name, set) in &ours {
        if kicad_sets.iter().any(|(_, k)| *k == set) {
            continue;
        }
        let best = kicad_sets
            .iter()
            .max_by_key(|(_, k)| overlap(set, k))
            .filter(|(_, k)| overlap(set, k) > 0);
        let there = best.map_or_else(|| "[]".to_owned(), |(_, k)| set_text(k));
        issues.push(format!(
            "net `{name}` joins {} in the source and {there} in the layout",
            set_text(set)
        ));
    }
    for (name, set) in &kicad_sets {
        if ours.iter().all(|(_, o)| overlap(o, set) == 0) {
            issues.push(format!(
                "net `{name}` joins [] in the source and {} in the layout",
                set_text(set)
            ));
        }
    }
}
