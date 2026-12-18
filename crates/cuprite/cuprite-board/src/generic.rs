//! Unpicked `generic.<class>` parts (cuprite 7.12): the class pins, the written spec and the
//! nominal value `h_phys` reads.

use std::collections::BTreeMap;
use std::rc::Rc;

use cuprite_front::{Facet, Failure, GenericField, Part, PinAttr, Pos};
use regolith_carry::Value;
use regolith_num::Exact;
use regolith_units::UnitTable;

use crate::netlist::{Resolved, quoted};

/// What a generic part states beyond its class.
#[derive(Debug, Clone)]
pub(crate) struct Generic {
    /// Each body field as written.
    fields: Vec<(String, String)>,
    /// `size` or `package` as written, else `none`.
    pub(crate) package: String,
    /// The nominal of the class value field in its base unit, else `none`.
    pub(crate) value: String,
}

impl Generic {
    /// The value of body field `key`, as written.
    pub(crate) fn field(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find_map(|(k, v)| (k == key).then_some(v.as_str()))
    }

    /// The `spec` map of the `parts` row.
    pub(crate) fn spec(&self) -> Value {
        Value::Map(
            self.fields
                .iter()
                .map(|(k, v)| (k.clone(), quoted(v)))
                .collect(),
        )
    }
}

/// The value field and base unit of a class, when it has one.
fn value_field(class: &str) -> Option<(&'static str, &'static str)> {
    match class {
        "resistor" => Some(("r", "ohm")),
        "capacitor" => Some(("c", "F")),
        "inductor" => Some(("l", "H")),
        _ => None,
    }
}

fn internal(e: &dyn std::fmt::Display, at: &Pos) -> Failure {
    Failure::not_built(format!("this value ({e})"), at)
}

/// The quantity that begins `field`, in `base`: the number times the unit's scale. A bound
/// (`>=`, `..`) has no nominal.
fn nominal(field: &GenericField, base: &str) -> Result<Option<String>, Failure> {
    let text = field.value.as_str();
    if text.contains("..") || !text.starts_with(|c: char| c.is_ascii_digit()) {
        return Ok(None);
    }
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
        .unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    let symbol: &str = rest
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or_default();
    let at = &field.at;
    let units = UnitTable::core().map_err(|e| internal(&e, at))?;
    let want = units.parse_unit(base).map_err(|e| internal(&e, at))?;
    let unit = units.parse_unit(symbol).ok();
    let Some(unit) = unit.filter(|u| u.dim() == want.dim()) else {
        let args = [("expr", text), ("kind", base)];
        return Err(Failure::user("R25301", at, &args));
    };
    let value = Exact::from_decimal(&number.replace('_', ""))
        .and_then(|n| n.checked_mul(unit.scale()))
        .and_then(|v| v.to_shortest_decimal())
        .map_err(|e| internal(&e, at))?;
    Ok(Some(format!("{value}{base}")))
}

/// Resolve a `generic.<class>` part. The classes built are `resistor`, `capacitor`,
/// `inductor` and the fixture `gpio_out`.
pub(crate) fn generic(part: &Part) -> Result<Resolved, Failure> {
    let identity = part.facet.join(".");
    let refused = |what: String| Err(Failure::not_built(what, &part.at));
    let [_, class] = part.facet.as_slice() else {
        return refused(format!("`{identity}`"));
    };
    let mut fields = BTreeMap::new();
    for f in &part.fields {
        if f.key == "elements" {
            return refused(format!("`{identity}` with `elements`"));
        }
        if fields.insert(f.key.as_str(), f).is_some() {
            return refused(format!("field `{}` written twice", f.key));
        }
    }
    let pins: &[&str] = match class.as_str() {
        "capacitor" if fields.get("polar").is_some_and(|f| f.value == "true") => &["a", "k"],
        "resistor" | "capacitor" | "inductor" | "switch" => &["p1", "p2"],
        "gpio_out" => &["o"],
        _ => return refused(format!("`{identity}`")),
    };
    let package = fields
        .get("size")
        .or_else(|| fields.get("package"))
        .map_or_else(
            || "none".to_owned(),
            |f| f.value.trim_matches('"').to_owned(),
        );
    let value = match value_field(class) {
        Some((key, base)) => match fields.get(key) {
            Some(f) => nominal(f, base)?,
            None => None,
        },
        None => None,
    };
    let facet = Facet {
        name: class.clone(),
        class: class.clone(),
        pins: pins.iter().map(|p| (*p).to_owned()).collect(),
        // The class ships `states: { pos: [open, closed], set_by: .user }` (cuprite 7.3).
        // The fixture output drives push-pull and rests low (cuprite 7.3, `firmware_absent`).
        pin_attrs: if class == "gpio_out" {
            BTreeMap::from([(
                "o".to_owned(),
                PinAttr {
                    kind: "signal".to_owned(),
                    drive: "push_pull".to_owned(),
                    reset: "low".to_owned(),
                    ..PinAttr::default()
                },
            )])
        } else {
            BTreeMap::new()
        },
        states: if class == "switch" {
            BTreeMap::from([(
                "pos".to_owned(),
                vec!["open".to_owned(), "closed".to_owned()],
            )])
        } else {
            BTreeMap::new()
        },
        ..Facet::default()
    };
    Ok(Resolved {
        identity,
        facet: Rc::new(facet),
        generic: Some(Generic {
            fields: part
                .fields
                .iter()
                .map(|f| (f.key.clone(), f.value.clone()))
                .collect(),
            package,
            value: value.unwrap_or_else(|| "none".to_owned()),
        }),
    })
}
