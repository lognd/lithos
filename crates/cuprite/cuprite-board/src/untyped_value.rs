//! E14 `C51401 tolerance_missing` over generic parts (cuprite 7.5 E14, 7.3 generic class table,
//! decision N14-C68): a field value is a typed quantity, a bound, a closed-enum word or a
//! row of `std.tables.eia_size`; never a free-form string.
//!
//! Slice 1 reads the body of `generic.<class>` parts only. Port bands, facet rows,
//! `leak_allowed` and `parasitic` are not stated by the rule list, so they are not read (E14
//! stays on the unchecked list). A field the class table does not list, and a value that is a
//! bare name, are left `unproved` (fail closed), never accepted silently.

use cuprite_front::{Board, Failure, GenericField, Part};
use regolith_units::UnitTable;

/// The `dielectric` words of the class table (7.3).
const DIELECTRIC: [&str; 14] = [
    ".c0g",
    ".u2j",
    ".x5r",
    ".x6s",
    ".x7r",
    ".x7s",
    ".x7t",
    ".x8r",
    ".y5v",
    ".z5u",
    ".al_electrolytic",
    ".al_polymer",
    ".tantalum",
    ".film",
];

/// The rows of `std.tables.eia_size` the spec names (7.3): the chip codes, the inductor codes
/// `0806`, `1008`, `1210` and the codes `1808`, `2220`.
const EIA_SIZE: [&str; 13] = [
    "0201", "0402", "0603", "0805", "1206", "1210", "2010", "1812", "2512", "0806", "1008", "1808",
    "2220",
];

/// The quantity fields a class row lists, and those that are the nominal value of the part
/// (a nominal states its tolerance; any other field is a bound on the facet row, 7.3).
fn class_row(class: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match class {
        "resistor" => (&["r", "p"], &["r"]),
        "capacitor" => (&["c", "v", "esr"], &["c"]),
        "inductor" => (&["l", "i_sat", "i", "dcr"], &["l"]),
        "ferrite" => (&["z", "i", "dcr"], &[]),
        "fuse" => (&["i_hold", "i_trip", "r", "v_dc_interrupt"], &[]),
        "diode" | "led" | "tvs" => (&["v_r", "i_f", "v_f", "v_clamp", "i_pp"], &[]),
        "fet" => (&["vds", "vgs", "rds_on", "rds_on_vgs", "qg", "v_th"], &[]),
        "bjt" => (&["vceo", "ic", "hfe"], &[]),
        "crystal" => (&["freq", "cl"], &[]),
        "switch" => (&["r_on", "i", "v"], &[]),
        _ => return None,
    })
}

/// Whether `text` is a number then a unit the table knows (`2.2kohm`, `16V`).
fn quantity(text: &str, units: &UnitTable) -> bool {
    let text = text.trim();
    let symbol = text.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '_');
    let number = &text[..text.len() - symbol.len()];
    number.starts_with(|c: char| c.is_ascii_digit())
        && !symbol.is_empty()
        && units.parse_unit(symbol).is_ok()
}

/// Why `text` is not a typed quantity or bound, or `None` when it is. A nominal with no
/// tolerance is typed here; `check_field` refuses a literal that states none (E14 ruling C).
fn untyped(text: &str, units: &UnitTable) -> Option<&'static str> {
    let text = text.trim();
    if text.starts_with('"') {
        return Some("a quoted string has no unit or tolerance");
    }
    for bound in [">=", "<="] {
        if let Some(rest) = text.strip_prefix(bound) {
            return (!quantity(rest, units)).then_some("a bound has no unit");
        }
    }
    if let Some((lo, hi)) = text.split_once("..=").or_else(|| text.split_once("..")) {
        let ok = quantity(lo, units) && quantity(hi.trim_start_matches('='), units);
        return (!ok).then_some("a range has no unit");
    }
    let value = text.split('~').next().unwrap_or(text);
    if let Some((nom, tol)) = value.split_once("+/-") {
        if !quantity(nom, units) {
            return Some("no unit");
        }
        return tol.trim().is_empty().then_some("no tolerance");
    }
    if let Some((nom, tol)) = value.split_once(".tol(") {
        if !quantity(nom, units) {
            return Some("no unit");
        }
        return (!tol.trim_end().ends_with(')')).then_some("no tolerance");
    }
    if !quantity(value, units) {
        return Some("no unit");
    }
    None
}

/// A bare name (a module parameter, a `let`): not a quantity read here.
fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

fn refuse(field: &GenericField, value: &str, what: &str) -> Failure {
    let mut at = field.at.clone();
    // `<key>: <value>`: the value starts after the key, the colon and one space.
    at.col += u32::try_from(field.key.len()).unwrap_or(0) + 2;
    let span = format!("{}:{}", at.line, at.col);
    let text = format!("{}: {value}", field.key);
    let args = [
        ("text", text.as_str()),
        ("span", span.as_str()),
        ("what", what),
        ("field", field.key.as_str()),
    ];
    Failure::user("C51401", &at, &args)
}

fn check_field(
    class: &str,
    field: &GenericField,
    units: &UnitTable,
) -> Result<Option<String>, Failure> {
    let value = field.value.trim();
    let unproved = || Some(format!("missing_fact {class}.{}", field.key));
    match field.key.as_str() {
        "package" => return Ok(None),
        "size" => {
            let metric = value
                .strip_prefix("metric(")
                .and_then(|r| r.strip_suffix(')'))
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
            if !(metric || EIA_SIZE.contains(&value)) {
                return Err(refuse(field, value, "size code not in std.tables.eia_size"));
            }
            return Ok(None);
        }
        "dielectric" if class == "capacitor" => {
            if !DIELECTRIC.contains(&value) {
                return Err(refuse(
                    field,
                    value,
                    "dielectric code not in the dielectric table",
                ));
            }
            return Ok(None);
        }
        "polar" if class == "capacitor" => {
            if !matches!(value, "true" | "false") {
                return Err(refuse(field, value, "polar is not true or false"));
            }
            return Ok(None);
        }
        _ => {}
    }
    let Some((row, nominal)) = class_row(class) else {
        return Ok(unproved());
    };
    if !row.contains(&field.key.as_str()) {
        return Ok(unproved());
    }
    if is_name(value) {
        return Ok(unproved());
    }
    let nominal = nominal.contains(&field.key.as_str());
    match untyped(value, units) {
        Some(why) => Err(refuse(field, value, why)),
        None if nominal && !states_tolerance(value) => {
            Err(refuse(field, value, "no tolerance or bound"))
        }
        None => Ok(None),
    }
}

/// A value that carries a tolerance or is a bound or range, not a bare nominal.
fn states_tolerance(text: &str) -> bool {
    text.contains("+/-")
        || text.contains(".tol(")
        || text.starts_with(">=")
        || text.starts_with("<=")
        || text.contains("..")
}

/// Run the check and record each unread field as an unproved E14 row.
///
/// # Errors
/// [`Failure::User`] `C51401` at the first untyped value.
pub(crate) fn note_unproved(board: &Board, erc: &mut crate::erc::Erc) -> Result<(), Failure> {
    for why in check_untyped_values(board)? {
        erc.unproved("E14", &why);
    }
    Ok(())
}

/// Refuse a generic part field that is no typed quantity, bound, enum word or size row
/// (`C51401 tolerance_missing`, at the value); the facts left unread come back as
/// `missing_fact <class>.<field>` for the row to report `unproved`.
///
/// # Errors
/// [`Failure::User`] `C51401` at the first such value.
pub(crate) fn check_untyped_values(board: &Board) -> Result<Vec<String>, Failure> {
    let units = UnitTable::core().map_err(|e| {
        let at = board
            .parts
            .first()
            .map(|p| p.at.clone())
            .unwrap_or_default();
        Failure::not_built(format!("the unit table ({e})"), &at)
    })?;
    let mut missing = Vec::new();
    for part in board.parts.iter().filter(|p| is_generic(p)) {
        let class = part.facet[1].as_str();
        for field in &part.fields {
            if let Some(why) = check_field(class, field, &units)? {
                missing.push(why);
            }
        }
    }
    missing.sort_unstable();
    missing.dedup();
    Ok(missing)
}

fn is_generic(part: &Part) -> bool {
    part.facet.len() == 2 && part.facet[0] == "generic"
}
