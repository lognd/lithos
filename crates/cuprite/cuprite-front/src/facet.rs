//! `.cupp` facets (cuprite 7.3b): the rows the netlist reads.

use std::collections::BTreeMap;

use crate::cursor::{Cursor, Failure, Source};

/// One facet. Rows the netlist does not read are kept only in [`Facet::text`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facet {
    /// The name in the package.
    pub name: String,
    /// `class:`.
    pub class: String,
    /// `package:`.
    pub package: String,
    /// `footprint:`, when written.
    pub footprint: Option<String>,
    /// The keys of `pins:` (or `positions:`).
    pub pins: Vec<String>,
    /// `pads:` of each pin row that lists them, by pin.
    pub pads: BTreeMap<String, Vec<String>>,
    /// `mech_pads:`: pads that are not compared with a layout (cuprite 7.20).
    pub mech_pads: Vec<String>,
    /// `genders:` of a connector family.
    pub genders: Vec<String>,
    /// `af:`, the functions of a pin.
    pub af: BTreeMap<String, Vec<String>>,
    /// The keys of `power_states:`.
    pub power_states: Vec<String>,
    /// `states:`: each state's values (`pos: [open, closed]`); `set_by`, `pin` and `levels` are
    /// not states.
    pub states: BTreeMap<String, Vec<String>>,
    /// The `pin_roles:` rows that name one pin.
    pub pin_roles: BTreeMap<String, String>,
    /// The `pin_roles:` rows that list one pin per channel.
    pub pin_role_lists: BTreeMap<String, Vec<String>>,
    /// `interfaces:` (v0.5): the named pin groups of one signal proto, by group name.
    pub interfaces: BTreeMap<String, Interface>,
    /// The keys of `debug:`.
    pub debug: Vec<String>,
    /// The value text of the rows a sense chain reads (`r`, `adc`, `csa`), layout and comments
    /// removed, by key (cuprite 7.5, decision N14-C155).
    pub rows: BTreeMap<String, String>,
    /// The whole declaration with comments and layout removed: what the facet hash covers.
    pub text: String,
}

/// One `interfaces` group: `i2c1: { proto: I2c.controller, sda: pb9, scl: pb8 }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Interface {
    /// `proto:`, the proto path with its face (`I2c.controller`).
    pub proto: String,
    /// The signal and the pin that carries it, in written order.
    pub signals: Vec<(String, String)>,
}

/// The facet rows whose value text a sense chain reads: a resistor's `r`, the MCU's `adc` and the
/// gate driver's `csa`.
const CHAIN_ROWS: [&str; 3] = ["r", "adc", "csa"];

/// A record `{ k: v, .. }`, `value` reading each value.
fn record<'a>(
    c: &mut Cursor<'a>,
    mut value: impl FnMut(&mut Cursor<'a>, &'a str) -> Result<(), Failure>,
) -> Result<(), Failure> {
    c.expect("{")?;
    c.list("}", |c| {
        let key = c.word()?;
        c.expect(":")?;
        value(c, key)
    })
}

/// The keys of a `pins:` or `positions:` record; the `pads: [..]` of a row goes into `pads`.
fn pin_rows(
    c: &mut Cursor<'_>,
    pads: &mut BTreeMap<String, Vec<String>>,
) -> Result<Vec<String>, Failure> {
    let mut out = Vec::new();
    record(c, |c, pin| {
        out.push(pin.to_owned());
        if c.peek() == "{" {
            let mut list = Vec::new();
            record(c, |c, key| {
                if key == "pads" && c.peek() == "[" {
                    list = c.word_list()?;
                }
                c.skip_until(&[",", "}"]);
                Ok(())
            })?;
            if !list.is_empty() {
                pads.insert(pin.to_owned(), list);
            }
        }
        c.skip_until(&[",", "}"]);
        Ok(())
    })?;
    Ok(out)
}

fn keys(c: &mut Cursor<'_>) -> Result<Vec<String>, Failure> {
    let mut out = Vec::new();
    record(c, |c, k| {
        out.push(k.to_owned());
        c.skip_until(&[",", "}"]);
        Ok(())
    })?;
    Ok(out)
}

/// Every facet of a `.cupp` file.
///
/// # Errors
/// The stage-1 codes of the shared parser; [`Failure::NotBuilt`] for a shape that is not a
/// facet list.
// frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::the_fields_quartzite_reads_match_the_authored_fixture
pub fn read_facets(src: Source<'_>) -> Result<Vec<Facet>, Failure> {
    let mut c = Cursor::new(src)?;
    let mut out = Vec::new();
    while !c.done() {
        let from = c.mark();
        c.expect("facet")?;
        let mut f = Facet {
            name: c.word()?.to_owned(),
            ..Facet::default()
        };
        record(&mut c, |c, key| {
            let value_from = c.mark();
            match key {
                "class" => c.word()?.clone_into(&mut f.class),
                "package" => c.next().trim_matches('"').clone_into(&mut f.package),
                "footprint" => f.footprint = Some(c.next().trim_matches('"').to_owned()),
                "pins" | "positions" => f.pins = pin_rows(c, &mut f.pads)?,
                "mech_pads" => f.mech_pads = c.word_list()?,
                "genders" => f.genders = c.word_list()?,
                "pin_roles" => record(c, |c, role| {
                    if c.peek() == "[" {
                        f.pin_role_lists.insert(role.to_owned(), c.word_list()?);
                    } else if c.peek() == "{" {
                        c.skip_group()?;
                    } else {
                        f.pin_roles.insert(role.to_owned(), c.next().to_owned());
                    }
                    Ok(())
                })?,
                "interfaces" => record(c, |c, group| {
                    let mut i = Interface::default();
                    record(c, |c, key| {
                        if key == "proto" {
                            i.proto = c.path()?.join(".");
                        } else {
                            i.signals.push((key.to_owned(), c.word()?.to_owned()));
                        }
                        Ok(())
                    })?;
                    f.interfaces.insert(group.to_owned(), i);
                    Ok(())
                })?,
                "debug" => f.debug = keys(c)?,
                "power_states" => f.power_states = keys(c)?,
                "states" => record(c, |c, state| {
                    if c.peek() == "[" && state != "levels" {
                        f.states.insert(state.to_owned(), c.word_list()?);
                    } else {
                        c.skip_until(&[",", "}"]);
                    }
                    Ok(())
                })?,
                "af" => record(c, |c, pin| {
                    let mut list = Vec::new();
                    c.expect("[")?;
                    c.list("]", |c| {
                        // A function is written bare or quoted.
                        if c.peek().starts_with('"') {
                            list.push(c.next().trim_matches('"').to_owned());
                        } else {
                            list.push(c.path()?.join("."));
                        }
                        Ok(())
                    })?;
                    f.af.insert(pin.to_owned(), list);
                    Ok(())
                })?,
                _ => {}
            }
            c.skip_until(&[",", "}"]);
            if CHAIN_ROWS.contains(&key) {
                f.rows.insert(key.to_owned(), c.slice(value_from));
            }
            Ok(())
        })?;
        // The record-level `source` clause, up to the next declaration.
        c.skip_until(&["facet"]);
        f.text = c.joined(from);
        out.push(f);
    }
    Ok(out)
}
