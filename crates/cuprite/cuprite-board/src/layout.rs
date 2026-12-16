//! The layout view of a compiled board (cuprite 7.20, decision N14-C1): what a KiCad
//! `.kicad_pcb` file is compared with. The components are the placed parts, the connector of
//! each port and the testpoints, in canonical netlist order (byte order of the instance path),
//! each with the reference the export derives now (no locked map is read), its footprint ids,
//! its pads and the pads of each net.

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Facet, Failure, Pos};

use crate::netlist::{Pins, Resolved};

/// One exported component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// The facet class (`mounting_hole`, `connector`, ..; `testpoint` for a testpoint).
    pub class: String,
    /// The instance path (`d1`, `q[0]`, a testpoint name).
    pub path: String,
    /// The reference the export derives: `<prefix><n>`, or the one a `refdes` entry fixes.
    pub reference: String,
    /// The footprint ids the facet names, one per `any_of` member; empty when none is named
    /// (listed, not a difference) or the table that lists it is not shipped.
    pub footprints: Vec<String>,
    /// Every pad the facet lists, sorted; empty when the facet lists none.
    pub pads: Vec<String>,
    /// The facet's `mech_pads`: pads that are not compared.
    pub mech_pads: Vec<String>,
    /// The pads of the thermal tab (cuprite 7.20 positions): those of the pin of kind
    /// `exposed_pad`, else of the `thermal` pin role; `None` when the part has neither, or when
    /// the pads of that pin are not listed.
    pub thermal_pads: Option<Vec<String>>,
}

/// One net with the (instance path, pad) pairs on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetPads {
    /// The cuprite net, rail or reference name.
    pub name: String,
    /// The pads on it.
    pub pads: BTreeSet<(String, String)>,
}

/// The authored `mech { outline: .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outline {
    /// `rect(w, h)`: the extents in nanometres. Its place in `frame.board` is not stated, so
    /// only the extents are compared.
    Rect {
        /// Width, nm.
        width_nm: i64,
        /// Height, nm.
        height_nm: i64,
    },
    /// Any other outline (a polygon, a length this reader does not know): the text as written.
    Other(String),
}

/// One `mounting_holes` entry of the authored `mech { }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hole {
    /// `pos: [x, y]` in `frame.board`, nanometres; `None` when it is not two lengths.
    pub pos: Option<(i64, i64)>,
    /// The name (a `mounting_hole` part).
    pub name: String,
}

/// One `thermal_pads` entry of the authored `mech { }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThermalPad {
    /// The name (an instance path).
    pub name: String,
    /// `pose: [x, y]` in `frame.board`, nanometres; `None` when it is not two lengths.
    pub pose: Option<(i64, i64)>,
}

/// What the layout comparison reads of a board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// The board name (the link UUID of a part is derived from it).
    pub board: String,
    /// The `layout: kicad_pcb("..")` path as written.
    pub file: String,
    /// Where a layout diagnostic points: the start of the board source.
    pub at: Pos,
    /// The components in canonical order.
    pub components: Vec<Component>,
    /// The nets, rails and references.
    pub nets: Vec<NetPads>,
    /// The authored outline; `None` when the board has no `mech { outline: .. }`.
    pub outline: Option<Outline>,
    /// `origin: [x, y]` of the `layout:` line: the KiCad position of the `frame.board` origin, nm;
    /// `None` when the line states none or it is not two lengths.
    pub origin: Option<(i64, i64)>,
    /// The `mounting_holes` of the authored `mech { }`, in source order.
    pub holes: Vec<Hole>,
    /// The `thermal_pads` of the authored `mech { }`, in source order.
    pub thermal: Vec<ThermalPad>,
}

/// The reference prefix of a facet class (cuprite 7.20 Paths).
fn prefix(class: &str) -> &'static str {
    match class {
        "resistor" => "R",
        "capacitor" => "C",
        "inductor" | "ferrite" => "L",
        "fuse" => "F",
        "diode" | "led" | "tvs" => "D",
        "fet" | "bjt" => "Q",
        "crystal" => "Y",
        "switch" => "SW",
        "connector" => "J",
        "testpoint" => "TP",
        "mounting_hole" => "H",
        "net_tie" => "NT",
        _ => "U",
    }
}

/// The pads a pin sits on: its `pads` row, else for a generic part `p<n>` is pad `<n>`.
fn pads_of(r: &Resolved, pin: &str, at: &Pos) -> Result<Vec<String>, Failure> {
    if let Some(p) = r.facet.pads.get(pin) {
        return Ok(p.clone());
    }
    match (&r.generic, pin.strip_prefix('p')) {
        (Some(_), Some(n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => {
            Ok(vec![n.to_owned()])
        }
        _ => {
            let what = format!(
                "the pads of pin `{pin}` of `{}` (no `pads` row)",
                r.identity
            );
            Err(Failure::not_built(what, at))
        }
    }
}

/// Every pad the facet lists, sorted.
fn all_pads(r: &Resolved, at: &Pos) -> Result<Vec<String>, Failure> {
    let mut out = BTreeSet::new();
    if r.facet.pads.is_empty() && r.generic.is_none() {
        return Ok(Vec::new());
    }
    for pin in &r.facet.pins {
        out.extend(pads_of(r, pin, at)?);
    }
    Ok(out.into_iter().collect())
}

/// The pads of the tab of a part: its pin of kind `exposed_pad`, else the pin its `pin_roles`
/// row `thermal` names; `None` when it has neither or the pin's pads are not known.
fn thermal_pads_of(r: &Resolved, at: &Pos) -> Option<Vec<String>> {
    let pin = r
        .facet
        .pin_attrs
        .iter()
        .find(|(_, a)| a.kind == "exposed_pad")
        .map(|(p, _)| p.as_str())
        .or_else(|| r.facet.pin_roles.get("thermal").map(String::as_str))?;
    pads_of(r, pin, at).ok()
}

/// The footprint ids of a part: a facet's `footprint`, every member's for an `any_of` slot.
fn footprints(path: &str, board: &Board, pins: &Pins, members: &[Resolved]) -> Vec<String> {
    let base = path.split('[').next().unwrap_or(path);
    let slot = board
        .parts
        .iter()
        .any(|p| p.name == base && !p.alternates.is_empty());
    let ids = |f: &Facet| f.footprint.clone();
    if slot && !members.is_empty() {
        return members.iter().filter_map(|m| ids(&m.facet)).collect();
    }
    pins.parts
        .get(path)
        .filter(|r| r.generic.is_none())
        .and_then(|r| ids(&r.facet))
        .into_iter()
        .collect()
}

/// The references: a declared one is fixed; the rest take the next number of their prefix that
/// no declared or earlier reference holds, in canonical order.
fn references(board: &Board, classes: &BTreeMap<String, &str>) -> BTreeMap<String, String> {
    let declared: BTreeMap<&str, &str> = board
        .refdes
        .iter()
        .flat_map(|r| r.parts.iter())
        .map(|(p, r, _)| (p.as_str(), r.as_str()))
        .collect();
    let mut taken: BTreeSet<String> = declared.values().map(|r| (*r).to_owned()).collect();
    let mut counters: BTreeMap<&str, u32> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for (path, class) in classes {
        if let Some(r) = declared.get(path.as_str()) {
            out.insert(path.clone(), (*r).to_owned());
            continue;
        }
        let pre = prefix(class);
        let n = counters.entry(pre).or_insert(0);
        let reference = loop {
            *n += 1;
            let r = format!("{pre}{n}");
            if taken.insert(r.clone()) {
                break r;
            }
        };
        out.insert(path.clone(), reference);
    }
    out
}

/// The net each pin is on, as sets of (instance path, pad) by name.
fn nets(board: &Board, pins: &Pins, at: &Pos) -> Result<Vec<NetPads>, Failure> {
    let mut by_name: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    let mut add = |name: &str, members: &[&cuprite_front::Member]| -> Result<(), Failure> {
        let set = by_name.entry(name.to_owned()).or_default();
        for m in members {
            let (part, pin) = pins.physical(m)?;
            if part.is_empty() {
                continue;
            }
            let r = pins
                .parts
                .get(&part)
                .ok_or_else(|| Failure::not_built(&part, at))?;
            for pad in pads_of(r, &pin, at)? {
                set.insert((part.clone(), pad));
            }
        }
        Ok(())
    };
    for n in &board.nets {
        add(&n.name, &n.members.iter().collect::<Vec<_>>())?;
    }
    for r in &board.rails {
        let all: Vec<&cuprite_front::Member> = std::iter::once(&r.from).chain(&r.members).collect();
        add(&r.name, &all)?;
    }
    for r in &board.refs {
        add(&r.name, &r.members.iter().collect::<Vec<_>>())?;
    }
    for (tp, net) in &board.testpoint_nets {
        by_name
            .entry(net.clone())
            .or_default()
            .insert((tp.clone(), "1".to_owned()));
    }
    Ok(by_name
        .into_iter()
        .map(|(name, pads)| NetPads { name, pads })
        .collect())
}

/// The layout view of `board`, when it names a `kicad_pcb` file.
///
/// # Errors
/// [`Failure::NotBuilt`] for a board whose components or references this view does not carry.
pub(crate) fn model(
    board: &Board,
    pins: &Pins,
    source: &str,
    slots: &BTreeMap<String, Vec<Resolved>>,
) -> Option<Result<Layout, Failure>> {
    let file = board.layout.clone()?;
    let at = Pos {
        path: source.to_owned(),
        line: 1,
        col: 1,
    };
    Some(build(board, pins, file, at, slots))
}

fn build(
    board: &Board,
    pins: &Pins,
    file: String,
    at: Pos,
    slots: &BTreeMap<String, Vec<Resolved>>,
) -> Result<Layout, Failure> {
    if !board.insts.is_empty() || !board.module_insts.is_empty() {
        return Err(Failure::not_built(
            "the layout comparison of a board with `inst` lines",
            &at,
        ));
    }
    if board.refdes.as_ref().is_some_and(|r| r.by_class) {
        return Err(Failure::not_built(
            "`refdes` `by_class` in the layout comparison",
            &at,
        ));
    }
    let mut classes: BTreeMap<String, &str> = BTreeMap::new();
    for (path, r) in &pins.parts {
        if r.facet.class != "cable" {
            classes.insert(path.clone(), r.facet.class.as_str());
        }
    }
    for tp in &board.testpoints {
        classes.insert(tp.clone(), "testpoint");
    }
    let refs = references(board, &classes);
    let mut components = Vec::new();
    for path in classes.keys() {
        let reference = refs[path].clone();
        let component = match pins.parts.get(path) {
            Some(r) => {
                let base = path.split('[').next().unwrap_or(path);
                let members = slots.get(base).map_or(&[][..], Vec::as_slice);
                Component {
                    class: r.facet.class.clone(),
                    path: path.clone(),
                    reference,
                    footprints: footprints(path, board, pins, members),
                    pads: all_pads(r, &at)?,
                    mech_pads: r.facet.mech_pads.clone(),
                    thermal_pads: thermal_pads_of(r, &at),
                }
            }
            None => Component {
                class: "testpoint".to_owned(),
                path: path.clone(),
                reference,
                footprints: Vec::new(),
                pads: vec!["1".to_owned()],
                mech_pads: Vec::new(),
                thermal_pads: None,
            },
        };
        components.push(component);
    }
    Ok(Layout {
        board: board.name.clone(),
        file,
        nets: nets(board, pins, &at)?,
        outline: board.mech.as_deref().and_then(outline),
        origin: board.layout_args.as_deref().and_then(origin),
        holes: board.mech.as_deref().map(holes).unwrap_or_default(),
        thermal: board.mech.as_deref().map(thermal).unwrap_or_default(),
        at,
        components,
    })
}

/// A length as nanometres: `20mm`, `2.5cm`, `0.5in`, `1m`, `300um`, `40mil`.
fn length_nm(text: &str) -> Option<i64> {
    let t = text.trim();
    let split = t.find(|c: char| c.is_ascii_alphabetic())?;
    let (num, unit) = t.split_at(split);
    let per_unit: f64 = match unit {
        "mm" => 1e6,
        "cm" => 1e7,
        "m" => 1e9,
        "um" => 1e3,
        "in" => 2.54e7,
        "mil" => 2.54e4,
        _ => return None,
    };
    let n: f64 = num.trim().parse().ok()?;
    #[allow(clippy::cast_possible_truncation)]
    Some((n * per_unit).round() as i64)
}

/// The `outline:` entry of a `mech { .. }` row as written.
fn outline(mech: &str) -> Option<Outline> {
    let rest = mech
        .split_once("outline")?
        .1
        .trim_start()
        .strip_prefix(':')?;
    let rest = rest.trim_start();
    let other = || {
        let end = rest.find(" in ").unwrap_or(rest.len());
        Some(Outline::Other(rest[..end].trim().to_owned()))
    };
    let Some(args) = rest.strip_prefix("rect(").and_then(|r| r.split_once(')')) else {
        return other();
    };
    let parts: Vec<&str> = args.0.split(',').collect();
    match parts.as_slice() {
        [w, h] => match (length_nm(w), length_nm(h)) {
            (Some(width_nm), Some(height_nm)) => Some(Outline::Rect {
                width_nm,
                height_nm,
            }),
            _ => other(),
        },
        _ => other(),
    }
}

/// `[x, y]` as two lengths in nanometres.
fn pair_nm(text: &str) -> Option<(i64, i64)> {
    let inner = text.trim().strip_prefix('[')?.strip_suffix(']')?;
    let mut it = inner.split(',');
    let (x, y) = (it.next()?, it.next()?);
    if it.next().is_some() {
        return None;
    }
    Some((length_nm(x)?, length_nm(y)?))
}

/// `origin: [x, y]` of the arguments of a `kicad_pcb(..)` call.
fn origin(args: &str) -> Option<(i64, i64)> {
    let rest = args
        .split_once("origin")?
        .1
        .trim_start()
        .strip_prefix(':')?;
    let end = rest.find(']')? + 1;
    pair_nm(&rest[..end])
}

/// The text of the brace group that starts at `text[0]` (`{`), without the braces; strings are
/// skipped so a brace inside one does not count. Returns the group and what follows it.
fn group(text: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let mut quoted = false;
    for (i, ch) in text.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '{' if !quoted => depth += 1,
            '}' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return Some((&text[1..i], &text[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

/// The `<key>: { <name>: { <field>: [x, y] .. }, .. }` entries of a `mech { .. }` row, as
/// (name, value) with the value `None` when it is not two lengths.
fn entries(mech: &str, key: &str, field: &str) -> Vec<(String, Option<(i64, i64)>)> {
    let Some(rest) = mech
        .split_once(key)
        .map(|(_, r)| r.trim_start())
        .and_then(|r| r.strip_prefix(':'))
        .map(str::trim_start)
        .filter(|r| r.starts_with('{'))
    else {
        return Vec::new();
    };
    let Some((mut body, _)) = group(rest) else {
        return Vec::new();
    };
    let field = format!("{field}:");
    let mut out = Vec::new();
    while let Some((name, tail)) = body.split_once(':') {
        let tail = tail.trim_start();
        let Some((entry, after)) = group(tail).filter(|_| tail.starts_with('{')) else {
            break;
        };
        let value = entry
            .split_once(field.as_str())
            .map(|(_, r)| r.trim_start())
            .and_then(|r| r.find(']').map(|e| &r[..=e]))
            .and_then(pair_nm);
        out.push((name.trim().trim_start_matches(',').trim().to_owned(), value));
        body = after;
    }
    out
}

/// The `mounting_holes: { <name>: { pos: [x, y] .. }, .. }` entries of a `mech { .. }` row.
fn holes(mech: &str) -> Vec<Hole> {
    entries(mech, "mounting_holes", "pos")
        .into_iter()
        .map(|(name, pos)| Hole { pos, name })
        .collect()
}

/// The `thermal_pads: { <name>: { pose: [x, y] .. }, .. }` entries of a `mech { .. }` row.
fn thermal(mech: &str) -> Vec<ThermalPad> {
    entries(mech, "thermal_pads", "pose")
        .into_iter()
        .map(|(name, pose)| ThermalPad { name, pose })
        .collect()
}
