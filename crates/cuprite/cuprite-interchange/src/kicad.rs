//! The layout comparison (cuprite 7.20): a `.kicad_pcb` file against the board's layout view.

use std::collections::{BTreeMap, BTreeSet};

use cuprite_board::{Component, Layout, Outline};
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

/// One copper pad: on a copper layer, in footprint coordinates (millimetres, KiCad axes).
struct CopperPad {
    name: String,
    x: f64,
    y: f64,
    /// Square millimetres; `None` for a shape this reader gives no area (named, not guessed).
    area: Result<f64, String>,
}

/// One footprint of the layout.
struct Footprint {
    id: String,
    reference: String,
    uuid: Option<String>,
    lithos_path: Option<String>,
    attrs: Vec<String>,
    /// The footprint origin `(at x y ..)`, nm.
    at: Option<(i64, i64)>,
    /// The footprint angle `(at x y a)` in degrees, counter-clockwise seen from the front.
    angle: f64,
    /// The footprint is on the back copper side (`(layer "B.Cu")`).
    back: bool,
    /// The copper pads, with the area of each.
    copper: Vec<CopperPad>,
    /// (pad, net name); an unconnected pad has an empty net.
    pads: Vec<(String, String)>,
}

fn property<'a>(fp: &'a Node, name: &str) -> Option<&'a str> {
    fp.children("property")
        .find(|p| p.items().get(1).and_then(Node::atom) == Some(name))
        .and_then(|p| p.items().get(2))
        .and_then(Node::atom)
}

/// The numbers after the head of the child `name`, as millimetres.
fn numbers(n: &Node, name: &str) -> Vec<f64> {
    n.children(name)
        .next()
        .map(|c| c.items().iter().skip(1))
        .into_iter()
        .flatten()
        .filter_map(Node::atom)
        .filter_map(|a| a.parse().ok())
        .collect()
}

/// A copper pad of a footprint: its name, its place and the area its shape and size give.
fn copper_pad(p: &Node) -> CopperPad {
    let name = p
        .items()
        .get(1)
        .and_then(Node::atom)
        .unwrap_or("")
        .to_owned();
    let at = numbers(p, "at");
    let size = numbers(p, "size");
    let shape = p.items().get(3).and_then(Node::atom).unwrap_or("");
    let area = match (shape, size.as_slice()) {
        ("rect", [w, h, ..]) => Ok(w * h),
        ("circle", [d, ..]) => Ok(std::f64::consts::PI * d * d / 4.0),
        ("oval", [w, h, ..]) => {
            let r = w.min(*h) / 2.0;
            Ok(w * h - (4.0 - std::f64::consts::PI) * r * r)
        }
        ("roundrect", [w, h, ..]) => match numbers(p, "roundrect_rratio").first() {
            Some(ratio) => {
                let r = ratio * w.min(*h);
                Ok(w * h - (4.0 - std::f64::consts::PI) * r * r)
            }
            None => Err("a `roundrect` pad with no `roundrect_rratio`".to_owned()),
        },
        (other, _) => Err(format!("a `{other}` pad (no area is read for it)")),
    };
    CopperPad {
        name,
        x: at.first().copied().unwrap_or(0.0),
        y: at.get(1).copied().unwrap_or(0.0),
        area,
    }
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
            let at = point(fp, "at");
            let angle = fp
                .children("at")
                .next()
                .and_then(|n| n.items().get(3))
                .and_then(Node::atom)
                .and_then(|a| a.parse().ok())
                .unwrap_or(0.0);
            let copper = fp
                .children("pad")
                .filter(|p| {
                    p.children("layers")
                        .flat_map(|l| l.items().iter().skip(1))
                        .filter_map(Node::atom)
                        .any(|l| l.ends_with(".Cu"))
                })
                .map(copper_pad)
                .collect();
            Footprint {
                id,
                reference: property(fp, "Reference").unwrap_or("").to_owned(),
                uuid,
                lithos_path: property(fp, "lithos.path").map(str::to_owned),
                attrs,
                at,
                angle,
                back: fp.field("layer").is_some_and(|l| l == "B.Cu"),
                copper,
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
    let outline = outline_issue(layout, &root)?;
    let (positions, notes) = position_issues(layout, &owner)?;
    out.not_compared = not_compared(layout);
    out.not_compared.extend(notes);
    let mut ds = Vec::new();
    if !issues.is_empty() {
        let f = Failure::user(
            "C53603",
            at,
            &[("file", &layout.file), ("what", &issues.join("; "))],
        );
        if let Failure::User(d) = f {
            ds.extend(d);
        }
    }
    for f in outline.into_iter().chain(positions) {
        if let Failure::User(d) = f {
            ds.extend(d);
        }
    }
    if ds.is_empty() {
        return Ok(out);
    }
    Err(Failure::User(ds))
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

/// Tolerance of the outline comparison: 0.05 mm, in nanometres.
const TOLERANCE_NM: i64 = 50_000;

/// Nanometres of a millimetre coordinate.
fn nm(mm: &str) -> Option<i64> {
    let v: f64 = mm.parse().ok()?;
    #[allow(clippy::cast_possible_truncation)]
    Some((v * 1e6).round() as i64)
}

/// The `(x, y)` of the child `name` of a graphic, in nanometres.
fn point(g: &Node, name: &str) -> Option<(i64, i64)> {
    let items = g.children(name).next()?.items();
    Some((nm(items.get(1)?.atom()?)?, nm(items.get(2)?.atom()?)?))
}

/// The bounding box (min x, min y, max x, max y) of the `Edge.Cuts` graphics of the board.
fn edge_cuts(root: &Node, at: &Pos) -> Result<Option<(i64, i64, i64, i64)>, Failure> {
    let mut pts: Vec<(i64, i64)> = Vec::new();
    for g in root.items() {
        let Some(head) = g.head().filter(|h| h.starts_with("gr_")) else {
            continue;
        };
        if g.field("layer") != Some("Edge.Cuts") {
            continue;
        }
        let bad = || Failure::not_built(format!("an unreadable `{head}` graphic on Edge.Cuts"), at);
        match head {
            "gr_rect" | "gr_line" => {
                pts.push(point(g, "start").ok_or_else(bad)?);
                pts.push(point(g, "end").ok_or_else(bad)?);
            }
            "gr_circle" => {
                let c = point(g, "center").ok_or_else(bad)?;
                let e = point(g, "end").ok_or_else(bad)?;
                #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
                let r = (((e.0 - c.0) as f64).hypot((e.1 - c.1) as f64)).round() as i64;
                pts.push((c.0 - r, c.1 - r));
                pts.push((c.0 + r, c.1 + r));
            }
            "gr_poly" => {
                let xy: Vec<(i64, i64)> = g
                    .children("pts")
                    .flat_map(|p| p.children("xy"))
                    .map(|n| {
                        let i = n.items();
                        Some((nm(i.get(1)?.atom()?)?, nm(i.get(2)?.atom()?)?))
                    })
                    .collect::<Option<_>>()
                    .ok_or_else(bad)?;
                pts.extend(xy);
            }
            _ => {
                return Err(Failure::not_built(
                    format!("a `{head}` graphic on Edge.Cuts (its extent is not computed)"),
                    at,
                ));
            }
        }
    }
    let Some(&(x0, y0)) = pts.first() else {
        return Ok(None);
    };
    Ok(Some(pts.iter().fold((x0, y0, x0, y0), |b, p| {
        (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1))
    })))
}

/// A length of nanometres as `<n>mm`, trailing zeros trimmed.
fn mm_text(v: i64) -> String {
    let s = format!("{}.{:06}", v / 1_000_000, (v % 1_000_000).abs());
    format!("{}mm", s.trim_end_matches('0').trim_end_matches('.'))
}

/// A point of nanometres as `[x, y]` in millimetres.
fn pair_text(p: (i64, i64)) -> String {
    format!("[{}, {}]", mm_text(p.0), mm_text(p.1))
}

/// One `C53604` per authored `mounting_holes` entry that disagrees with the footprint origin of
/// its `mounting_hole` part by more than 0.05 mm (`no_part`: the name is no such part). The
/// layout position is stated in `frame.board`: x with KiCad x, y against KiCad y, about `origin`.
fn hole_issues(
    layout: &Layout,
    owner: &BTreeMap<String, &Footprint>,
) -> Result<Vec<Failure>, Failure> {
    let mut ds = Vec::new();
    let mut push = |f: Failure| ds.push(f);
    for h in &layout.holes {
        let part = layout
            .components
            .iter()
            .any(|c| c.path == h.name && c.class == "mounting_hole");
        let Some(pos) = h.pos else {
            return Err(Failure::not_built(
                format!("`mech.mounting_holes.{}.pos` that is not `[x, y]`", h.name),
                &layout.at,
            ));
        };
        let name = format!("mounting_holes.{}", h.name);
        if !part {
            push(Failure::user(
                "C53604",
                &layout.at,
                &[
                    ("field", "mounting_holes"),
                    ("name", &h.name),
                    ("authored", &pair_text(pos)),
                    ("layout", "no `mounting_hole` part of that name (no_part)"),
                ],
            ));
            continue;
        }
        let (Some(origin), Some(fp)) = (layout.origin, owner.get(&h.name)) else {
            continue;
        };
        let Some(at) = fp.at else {
            return Err(Failure::not_built(
                format!("the footprint origin of `{}` (`{name}`)", h.name),
                &layout.at,
            ));
        };
        let got = (at.0 - origin.0, origin.1 - at.1);
        if (got.0 - pos.0).abs() > TOLERANCE_NM || (got.1 - pos.1).abs() > TOLERANCE_NM {
            push(Failure::user(
                "C53604",
                &layout.at,
                &[
                    ("field", "mounting_holes"),
                    ("name", &h.name),
                    ("authored", &pair_text(pos)),
                    ("layout", &pair_text(got)),
                ],
            ));
        }
    }
    Ok(ds)
}

/// The area-weighted centroid, in `frame.board` nanometres, of the copper pads of `fp` that sit
/// on the `tab` pads, or `None` when it has none. The footprint angle turns the pad positions
/// (KiCad: x' = x cos a + y sin a, y' = y cos a - x sin a, y down).
fn centroid(
    fp: &Footprint,
    at: (i64, i64),
    origin: (i64, i64),
    tab: &[String],
    layout: &Layout,
) -> Result<Option<(i64, i64)>, Failure> {
    let (sin, cos) = fp.angle.to_radians().sin_cos();
    let (mut weight, mut sx, mut sy) = (0.0_f64, 0.0_f64, 0.0_f64);
    for pad in fp.copper.iter().filter(|p| tab.contains(&p.name)) {
        let area = pad.area.clone().map_err(|what| {
            Failure::not_built(
                format!("{what} in the thermal pad centroid of pad `{}`", pad.name),
                &layout.at,
            )
        })?;
        weight += area;
        sx += area * (pad.x * cos + pad.y * sin);
        sy += area * (pad.y * cos - pad.x * sin);
    }
    if weight <= 0.0 {
        return Ok(None);
    }
    #[allow(clippy::cast_possible_truncation)]
    let to_nm = |mm: f64| (mm * 1e6).round() as i64;
    let (kx, ky) = (at.0 + to_nm(sx / weight), at.1 + to_nm(sy / weight));
    Ok(Some((kx - origin.0, origin.1 - ky)))
}

/// The `C53604` of the mounting holes and the thermal pads, and the entries listed, not compared.
fn position_issues(
    layout: &Layout,
    owner: &BTreeMap<String, &Footprint>,
) -> Result<(Vec<Failure>, Vec<String>), Failure> {
    let mut ds = hole_issues(layout, owner)?;
    let (pads, notes) = thermal_issues(layout, owner)?;
    ds.extend(pads);
    Ok((ds, notes))
}

/// One `C53604` per authored `thermal_pads` entry whose `pose` differs from the area-weighted
/// centroid of the copper pads of the part's tab by more than 0.05 mm (7.20 positions), and the
/// entries that are listed, not compared, each with its reason.
fn thermal_issues(
    layout: &Layout,
    owner: &BTreeMap<String, &Footprint>,
) -> Result<(Vec<Failure>, Vec<String>), Failure> {
    let (mut ds, mut notes) = (Vec::new(), Vec::new());
    for t in &layout.thermal {
        let name = &t.name;
        let Some(pose) = t.pose else {
            return Err(Failure::not_built(
                format!("`mech.thermal_pads.{name}.pose` that is not `[x, y]`"),
                &layout.at,
            ));
        };
        let Some(c) = layout.components.iter().find(|c| &c.path == name) else {
            notes.push(format!("thermal pad `{name}` (no part of that name)"));
            continue;
        };
        let Some(tab) = &c.thermal_pads else {
            notes.push(format!(
                "thermal pad `{name}` (the part has no readable pin of kind `exposed_pad` or `thermal` pin role)"
            ));
            continue;
        };
        let Some(origin) = layout.origin else {
            notes.push(format!(
                "position of thermal pad `{name}` (the `layout:` line states no readable `origin`)"
            ));
            continue;
        };
        let Some(fp) = owner.get(name) else {
            continue;
        };
        if fp.back {
            notes.push(format!(
                "thermal pad `{name}` (its footprint is on the back side; the side conversion is not read)"
            ));
            continue;
        }
        let Some(at) = fp.at else {
            return Err(Failure::not_built(
                format!("the footprint origin of `{name}` (`thermal_pads.{name}`)"),
                &layout.at,
            ));
        };
        let Some(got) = centroid(fp, at, origin, tab, layout)? else {
            continue;
        };
        if (got.0 - pose.0).abs() > TOLERANCE_NM || (got.1 - pose.1).abs() > TOLERANCE_NM {
            ds.push(Failure::user(
                "C53604",
                &layout.at,
                &[
                    ("field", "thermal_pads"),
                    ("name", name),
                    ("authored", &pair_text(pose)),
                    ("layout", &pair_text(got)),
                ],
            ));
        }
    }
    Ok((ds, notes))
}

/// `C53604` for an authored `rect(w, h)` outline whose extents differ from the `Edge.Cuts`
/// bounding box by more than 0.05 mm. Its place in `frame.board` is not stated, so only the
/// extents are compared.
fn outline_issue(layout: &Layout, root: &Node) -> Result<Option<Failure>, Failure> {
    let Some(Outline::Rect {
        width_nm,
        height_nm,
    }) = &layout.outline
    else {
        return Ok(None);
    };
    let got = edge_cuts(root, &layout.at)?.map(|b| (b.2 - b.0, b.3 - b.1));
    let agrees = got.is_some_and(|(w, h)| {
        (w - width_nm).abs() <= TOLERANCE_NM && (h - height_nm).abs() <= TOLERANCE_NM
    });
    if agrees {
        return Ok(None);
    }
    let authored = format!("{} x {}", mm_text(*width_nm), mm_text(*height_nm));
    let placed = got.map_or_else(
        || "no Edge.Cuts graphics".to_owned(),
        |(w, h)| format!("{} x {}", mm_text(w), mm_text(h)),
    );
    Ok(Some(Failure::user(
        "C53604",
        &layout.at,
        &[
            ("field", "outline"),
            ("name", "bbox"),
            ("authored", &authored),
            ("layout", &placed),
        ],
    )))
}

/// What the comparison does not read, each named.
fn not_compared(layout: &Layout) -> Vec<String> {
    let mut out = Vec::new();
    if layout.origin.is_none() && !layout.holes.is_empty() {
        out.push(
            "positions of mounting holes (the `layout:` line states no readable `origin`)"
                .to_owned(),
        );
    }
    out.extend(
        [
            "positions of connectors, the side of thermal pads and connectors, and the mount face (C53604 mech_layout_mismatch)",
            "a polygon outline",
            "variants and build axes",
            "net names",
            "the footprint of a generic part or a testpoint (the tables are not shipped)",
            "the lock file reference map",
        ]
        .map(str::to_owned),
    );
    out
}
