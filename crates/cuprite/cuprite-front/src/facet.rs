//! `.cupp` facets (cuprite 7.3b): the rows the netlist reads.

use std::collections::BTreeMap;

use crate::cursor::{Cursor, Failure, Pos, Source};

/// The class list of cuprite 7.3b: the one word `class:` takes.
const CLASSES: [&str; 27] = [
    "resistor",
    "capacitor",
    "inductor",
    "ferrite",
    "fuse",
    "diode",
    "led",
    "tvs",
    "fet",
    "bjt",
    "gate_driver",
    "mcu",
    "fpga",
    "opamp",
    "regulator",
    "adc",
    "sensor",
    "thermistor",
    "ic",
    "crystal",
    "switch",
    "connector",
    "cable",
    "testpoint",
    "mounting_hole",
    "net_tie",
    "motor",
];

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
    /// `v_ref:` of the facet: the `ground` pin its pins are read against unless a pin row states
    /// its own (E12, decision N14-L903), empty when not stated.
    pub v_ref: String,
    /// `genders:` of a connector family.
    pub genders: Vec<String>,
    /// `af:`, the functions of a pin.
    pub af: BTreeMap<String, Vec<String>>,
    /// The keys of `power_states:`.
    pub power_states: Vec<String>,
    /// The `pins:` key of each power state that states one (decision N14-C194), by state. A state
    /// with no `pins` key has no entry: there is no default.
    pub state_pins: BTreeMap<String, StatePins>,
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
    /// `kind`, `drive` and `reset` of each pin row that states them, by pin.
    pub pin_attrs: BTreeMap<String, PinAttr>,
    /// `joins:` of each pin row that states it: the pin whose net an `exposed_pad` must share,
    /// or `none`.
    pub pad_joins: BTreeMap<String, String>,
    /// The `paths` rows (cuprite 7.3 Conduction paths, 7.3b); a `join` row is kept as one row
    /// with `join` set.
    pub paths: Vec<PathRow>,
    /// The `logic` rows by output pin.
    pub logic: BTreeMap<String, LogicRow>,
    /// `elements: [a <-> b, ..]` (7.3b Multi-element parts): the pin pairs in the order of the
    /// class's role pins. Empty when the row is absent or is not a pair list (`elements: <n>`).
    pub elements: Vec<(String, String)>,
    /// `i2c:` (7.3b): the bus records of a controller, by bus name.
    pub i2c: BTreeMap<String, I2cBus>,
    /// `i2c_target: { addr, strap }` (7.3b): the base address and the weight of each strap pin.
    pub i2c_target: Option<I2cTarget>,
    /// `spi:` (7.3b): the modes a target accepts and its select pin (decision N14-L921).
    pub spi: SpiFacet,
    /// The whole declaration with comments and layout removed: what the facet hash covers.
    pub text: String,
}

impl Facet {
    /// The cathode pins of a `diode` facet: the second pin of each `elements` pair, else the
    /// pin `k` of a two-pin diode. Empty for any other class.
    #[must_use]
    pub fn cathodes(&self) -> Vec<&str> {
        if self.class != "diode" {
            return Vec::new();
        }
        let mut out: Vec<&str> = Vec::new();
        let ends = self.elements.iter().map(|(_, k)| k.as_str());
        let lone = self.pins.iter().map(String::as_str).filter(|p| *p == "k");
        for k in ends.chain(lone.take(usize::from(self.elements.is_empty()))) {
            if !out.contains(&k) {
                out.push(k);
            }
        }
        out
    }
}

impl Facet {
    /// The anode pins of the `diode` element whose cathode is `cathode`: the first pin of each
    /// `elements` pair that ends there, else the pin `a` of a two-pin diode.
    #[must_use]
    pub fn anodes_of(&self, cathode: &str) -> Vec<&str> {
        if self.class != "diode" {
            return Vec::new();
        }
        if self.elements.is_empty() {
            let has = |p: &str| self.pins.iter().any(|q| q == p);
            return if cathode == "k" && has("k") && has("a") {
                vec!["a"]
            } else {
                Vec::new()
            };
        }
        let ends = self.elements.iter().filter(|(_, k)| k == cathode);
        ends.map(|(a, _)| a.as_str()).collect()
    }
}

/// The pairs of `[a<->b,..]` as joined token text; `None` when it is not a pair list.
fn element_pairs(joined: &str) -> Option<Vec<(String, String)>> {
    let inner = joined.strip_prefix('[')?.strip_suffix(']')?;
    let word = |w: &str| {
        let ok = !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        ok.then(|| w.to_owned())
    };
    inner
        .split(',')
        .filter(|item| !item.is_empty())
        .map(|item| {
            let (a, b) = item.split_once("<->")?;
            Some((word(a)?, word(b)?))
        })
        .collect()
}

/// One `i2c: { <bus>: { mode: fast, rise_time_max: 300ns } }` record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct I2cBus {
    /// `mode:` (`standard`, `fast`, ..), as written.
    pub mode: String,
    /// `rise_time_max:` as written (`300ns`), empty when the record states none.
    pub rise_time_max: String,
}

/// The `spi: { mode: 0, cs: cs_n }` row (decision N14-L921).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpiFacet {
    /// `mode:` as one integer or a list: the modes (CPOL, CPHA as 0..=3) the part accepts.
    /// Empty when the row states none (a controller states none).
    pub modes: Vec<u8>,
    /// `cs:` the select pin of the part, empty when the row states none.
    pub cs: String,
}

/// The largest 7-bit I2C address.
const I2C_ADDR_MAX: u64 = 0x7F;

/// `i2c_target: { addr: 0x28, strap: { a0: 1 } }` (7.3b, decisions N14-L909, N14-L910): the
/// 7-bit address is `addr` plus the weight of each `strap` pin held high.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct I2cTarget {
    /// The address with every strap pin low.
    pub addr: u32,
    /// The weight each strap pin adds when held high, by pin name.
    pub strap: BTreeMap<String, u32>,
}

/// The modes of `spi.mode`: the largest value, 0..=3.
const SPI_MODE_MAX: i64 = 3;

/// `C53125 facet_value_out_of_range` for the field `row.field` of the facet `facet`: the one
/// place a facet reader raises it (decision N14-L797). `range` is written as `0..=3`.
pub(crate) fn facet_value_out_of_range(
    at: &Pos,
    facet: &str,
    (row, field): (&str, &str),
    value: &str,
    range: &str,
) -> Failure {
    Failure::user(
        "C53125",
        at,
        &[
            ("facet", facet),
            ("row", row),
            ("field", field),
            ("value", value),
            ("range", range),
        ],
    )
}

/// One `mode` value: an integer in 0..=3.
fn spi_mode_value(c: &mut Cursor<'_>, facet: &str) -> Result<u8, Failure> {
    let at = c.pos();
    let from = c.mark();
    c.skip_until(&[",", "]", "}"]);
    let text = c.slice(from).replace(' ', "");
    let Ok(n) = text.parse::<i64>() else {
        let note = format!(
            "`spi.mode` of facet `{facet}` is an integer 0..=3 or a list of them, not `{text}`"
        );
        return Err(Failure::user_note("R10201", &at, note));
    };
    match u8::try_from(n) {
        Ok(m) if i64::from(m) <= SPI_MODE_MAX => Ok(m),
        _ => Err(facet_value_out_of_range(
            &at,
            facet,
            ("spi", "mode"),
            &text,
            "0..=3",
        )),
    }
}

fn spi_section(c: &mut Cursor<'_>, f: &mut Facet) -> Result<(), Failure> {
    let mut spi = SpiFacet::default();
    record(c, |c, key| {
        match key {
            "mode" if c.peek() == "[" => {
                c.next();
                c.list("]", |c| {
                    spi.modes.push(spi_mode_value(c, &f.name)?);
                    Ok(())
                })?;
            }
            "mode" => spi.modes.push(spi_mode_value(c, &f.name)?),
            "cs" => c.word()?.clone_into(&mut spi.cs),
            _ => c.skip_until(&[",", "}"]),
        }
        Ok(())
    })?;
    f.spi = spi;
    Ok(())
}

/// The `drive:` word of a pin that pulls its net high and cannot pull it low (decision
/// N14-L911). The one place the word is spelled.
pub const OPEN_SOURCE: &str = "open_source";

/// The closed list of `drive:` words (decision N14-L911, cuprite 7.3b).
pub const DRIVE_WORDS: [&str; 5] = [
    "push_pull",
    "open_drain",
    OPEN_SOURCE,
    "tri_state",
    "source",
];

/// The pin row keys the conduction tracer reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PinAttr {
    /// `kind:` (`signal`, `passive`, ..).
    pub kind: String,
    /// `drive:` (`push_pull`, `open_drain`, ..).
    pub drive: String,
    /// `reset:` (`low`, `high`, `high_z`, ..).
    pub reset: String,
    /// The sink facts of the row.
    pub sink: SinkAttr,
    /// `c_pin:` as written (`0pF..=10pF`), empty when the row states none.
    pub c_pin: String,
    /// `voh_min:` as written (`2.4V`), empty when not stated (empty is "not stated", never zero).
    pub voh_min: String,
    /// `vil_max:` as written, empty when not stated.
    pub vil_max: String,
    /// `vih_min:` as written, empty when not stated.
    pub vih_min: String,
    /// `ioh:` as written (`8mA`), the current `voh_min` holds at; empty when not stated.
    pub ioh: String,
    /// `role:` of the pin (`enable`), empty when not stated.
    pub role: String,
    /// `input: true`: the row states an input fact (E16, decision N14-L919).
    pub input: bool,
    /// `v_ref:` of the pin row: the `ground` pin the pin is read against (E12, decision
    /// N14-L903), empty when the row states none (the part's `v_ref` then applies).
    pub v_ref: String,
    /// `gate_out_state:` by power state (`unpowered`, `uvlo`, `reset`): `.low`, `.high` or `.hiz`
    /// as written. Empty when the row states none.
    pub gate_out_state: BTreeMap<String, String>,
}

/// The key a power-state record reads its per-state pin drive from (decision N14-C194). One
/// constant so a later ruling is one edit.
const STATE_PINS_KEY: &str = "pins";

/// The power states a `gate_out_state` row may name (decision N14-L623).
const GATE_STATES: [&str; 3] = ["unpowered", "uvlo", "reset"];

/// The words a `gate_out_state` value may take (decision N14-L623).
const GATE_LEVELS: [&str; 3] = [".low", ".high", ".hiz"];

/// The `pins:` key of one power state (decision N14-C194): a word `held` or `reset`, or a record
/// of per-pin lists. Carried as written; the ERC rows read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatePins {
    /// `held` or `reset` when the key is a word; empty when it is a record.
    pub word: String,
    /// `held: [..]` of the record form.
    pub held: Vec<String>,
    /// `reset: [..]` of the record form.
    pub reset: Vec<String>,
    /// `high_z: [..]` of the record form.
    pub high_z: Vec<String>,
}

/// `vol_max:` and `iol:` of a pin row as written, empty when the row states none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SinkAttr {
    /// `vol_max:` (`0.4V`).
    pub vol_max: String,
    /// `iol:` (`3mA`), the current `vol_max` holds at (E8).
    pub iol: String,
}

/// One `paths` row: `{ a, b, gate, model, when, .. }` or `{ join: [..] }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathRow {
    /// `a:`.
    pub a: String,
    /// `b:`.
    pub b: String,
    /// `gate:`: the pin a FET channel is read from.
    pub gate: Option<String>,
    /// `model:`: a PWL element instead of an ohmic one.
    pub model: Option<String>,
    /// `when:` entries, `(pin or state, value)`.
    pub when: Vec<(String, String)>,
    /// `join: [..]`, the pins joined inside the package.
    pub join: Vec<String>,
    /// `r:` the closed resistance band as written (`0ohm..=50mohm`), when the row states one.
    pub r: Option<String>,
}

/// One `logic` row: `y: { fn: xor, of: [a, b], sel: s }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogicRow {
    /// `fn:`.
    pub func: String,
    /// `of:`.
    pub of: Vec<String>,
    /// `sel:` of a `mux`.
    pub sel: Option<String>,
    /// `when: { oe: low }`: outside it the output is high impedance (7.3, decision N14-L904).
    pub when: Vec<(String, String)>,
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
const CHAIN_ROWS: [&str; 4] = ["r", "adc", "csa", "switching"];

/// The `[a <-> b, ..]` value of an `elements` key; a value that is not a list of pairs is empty.
fn element_list(c: &mut Cursor<'_>) -> Result<Vec<(String, String)>, Failure> {
    let from = c.mark();
    c.skip_group()?;
    let joined: String = c.words_from(from).iter().map(|w| w.0).collect();
    Ok(element_pairs(&joined).unwrap_or_default())
}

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

/// `when: { k: v, .. }` of a path row.
fn when_rows(c: &mut Cursor<'_>) -> Result<Vec<(String, String)>, Failure> {
    let mut out = Vec::new();
    record(c, |c, k| {
        out.push((k.to_owned(), c.next().to_owned()));
        Ok(())
    })?;
    Ok(out)
}

/// One `{ a: x, b: y, gate: g, when: { .. } }` or `{ join: [..] }` row.
fn path_row(c: &mut Cursor<'_>) -> Result<PathRow, Failure> {
    let mut row = PathRow::default();
    record(c, |c, key| {
        match key {
            "a" => c.word()?.clone_into(&mut row.a),
            "b" => c.word()?.clone_into(&mut row.b),
            "gate" => row.gate = Some(c.word()?.to_owned()),
            "model" => row.model = Some(c.word()?.to_owned()),
            "join" => row.join = c.word_list()?,
            "when" => row.when = when_rows(c)?,
            "r" => {
                let from = c.mark();
                c.skip_until(&[",", "}"]);
                row.r = Some(c.slice(from));
            }
            _ => c.skip_until(&[",", "}"]),
        }
        Ok(())
    })?;
    Ok(row)
}

/// `[ item, item, .. ]`, `item` reading each.
fn bracketed<'a, T>(
    c: &mut Cursor<'a>,
    item: fn(&mut Cursor<'a>) -> Result<T, Failure>,
) -> Result<Vec<T>, Failure> {
    c.expect("[")?;
    let mut all = Vec::new();
    while c.peek() != "]" {
        all.push(item(c)?);
        if !c.eat(",") {
            break;
        }
    }
    c.expect("]")?;
    Ok(all)
}

/// `paths: [ row, row, .. ]`.
fn path_rows(c: &mut Cursor<'_>) -> Result<Vec<PathRow>, Failure> {
    bracketed(c, path_row)
}

/// `logic: { y: { fn: xor, of: [a, b] }, .. }`.
fn logic_rows(c: &mut Cursor<'_>, out: &mut BTreeMap<String, LogicRow>) -> Result<(), Failure> {
    record(c, |c, pin| {
        let mut row = LogicRow::default();
        record(c, |c, key| {
            match key {
                "fn" => c.word()?.clone_into(&mut row.func),
                "of" => row.of = c.word_list()?,
                "sel" => row.sel = Some(c.word()?.to_owned()),
                "when" => row.when = when_rows(c)?,
                _ => c.skip_until(&[",", "}"]),
            }
            Ok(())
        })?;
        out.insert(pin.to_owned(), row);
        Ok(())
    })
}

/// The words `role:` of a `pins:` row takes (cuprite 7.3, decision N14-L919); `none` states an
/// ordinary data input.
pub const ROLE_WORDS: [&str; 5] = ["reset", "enable", "boot", "strap", "none"];

/// The keys of a `pins:` or `positions:` record; the `pads: [..]` of a row goes into `pads`.
fn pin_rows(
    c: &mut Cursor<'_>,
    pads: &mut BTreeMap<String, Vec<String>>,
    attrs: &mut BTreeMap<String, PinAttr>,
    joins: &mut BTreeMap<String, String>,
    check_role: bool,
) -> Result<Vec<String>, Failure> {
    let mut out = Vec::new();
    record(c, |c, pin| {
        out.push(pin.to_owned());
        if c.peek() == "{" {
            let mut list = Vec::new();
            let mut attr = PinAttr::default();
            record(c, |c, key| {
                match key {
                    "pads" if c.peek() == "[" => list = c.word_list()?,
                    "kind" => c.peek().clone_into(&mut attr.kind),
                    "drive" => c.peek().clone_into(&mut attr.drive),
                    "reset" => c.peek().clone_into(&mut attr.reset),
                    "joins" => {
                        joins.insert(pin.to_owned(), c.peek().to_owned());
                    }
                    "role" => {
                        if check_role && !ROLE_WORDS.contains(&c.peek()) {
                            let at = c.pos();
                            let note = format!(
                                "`role` takes one of {}; `{}` is none of them",
                                ROLE_WORDS.join(", "),
                                c.peek()
                            );
                            return Err(Failure::user_note("R10201", &at, note));
                        }
                        c.peek().clone_into(&mut attr.role);
                    }
                    "input" => attr.input = c.peek() == "true",
                    "v_ref" => c.peek().clone_into(&mut attr.v_ref),
                    "gate_out_state" if c.peek() == "{" => gate_out_state(c, &mut attr)?,
                    "vol_max" | "iol" | "c_pin" | "voh_min" | "vil_max" | "vih_min" | "ioh" => {
                        let from = c.mark();
                        c.skip_until(&[",", "}"]);
                        let text = c.slice(from);
                        match key {
                            "iol" => attr.sink.iol = text,
                            "c_pin" => attr.c_pin = text,
                            "voh_min" => attr.voh_min = text,
                            "vil_max" => attr.vil_max = text,
                            "vih_min" => attr.vih_min = text,
                            "ioh" => attr.ioh = text,
                            _ => attr.sink.vol_max = text,
                        }
                        return Ok(());
                    }
                    _ => {}
                }
                c.skip_until(&[",", "}"]);
                Ok(())
            })?;
            if !list.is_empty() {
                pads.insert(pin.to_owned(), list);
            }
            if attr != PinAttr::default() {
                attrs.insert(pin.to_owned(), attr);
            }
        }
        c.skip_until(&[",", "}"]);
        Ok(())
    })?;
    Ok(out)
}

/// `gate_out_state: { unpowered: .low, uvlo: .low, reset: .low }` of a pin row.
fn gate_out_state(c: &mut Cursor<'_>, attr: &mut PinAttr) -> Result<(), Failure> {
    record(c, |c, state| {
        let at = c.pos();
        let dot = c.eat(".");
        let level = format!("{}{}", if dot { "." } else { "" }, c.peek());
        if !GATE_STATES.contains(&state) || !GATE_LEVELS.contains(&level.as_str()) {
            let note = format!(
                "`gate_out_state` takes `unpowered`, `uvlo` or `reset` with one of {}; `{state}: {level}` is neither",
                GATE_LEVELS.join(", ")
            );
            return Err(Failure::user_note("R10201", &at, note));
        }
        c.next();
        attr.gate_out_state.insert(state.to_owned(), level);
        Ok(())
    })
}

/// `power_states: { <state>: { <supply>: <band>, pins: .. } }`: the state names, and the `pins`
/// key of each state that states one.
fn power_state_rows(c: &mut Cursor<'_>, f: &mut Facet) -> Result<(), Failure> {
    let mut names = Vec::new();
    record(c, |c, state| {
        names.push(state.to_owned());
        if c.peek() != "{" {
            c.skip_until(&[",", "}"]);
            return Ok(());
        }
        record(c, |c, key| {
            if key == STATE_PINS_KEY {
                let rec = state_pins(c)?;
                f.state_pins.insert(state.to_owned(), rec);
            } else {
                c.skip_until(&[",", "}"]);
            }
            Ok(())
        })
    })?;
    f.power_states = names;
    Ok(())
}

/// The value of a state's `pins` key: `held`, `reset` or `{ held: [..], reset: [..], high_z: [..] }`.
fn state_pins(c: &mut Cursor<'_>) -> Result<StatePins, Failure> {
    let at = c.pos();
    let bad = |what: &str| {
        let note = format!(
            "`{STATE_PINS_KEY}:` of a power state is `held`, `reset` or a record of `held`, `reset` and `high_z` pin lists, not {what}"
        );
        Failure::user_note("R10201", &at, note)
    };
    let mut rec = StatePins::default();
    if c.peek() == "{" {
        record(c, |c, list| {
            let target = match list {
                "held" => &mut rec.held,
                "reset" => &mut rec.reset,
                "high_z" => &mut rec.high_z,
                other => return Err(bad(&format!("the key `{other}`"))),
            };
            if c.peek() != "[" {
                return Err(bad("a value that is not a pin list"));
            }
            *target = c.word_list()?;
            Ok(())
        })?;
    } else {
        let word = c.peek();
        if word != "held" && word != "reset" {
            return Err(bad(&format!("`{word}`")));
        }
        word.clone_into(&mut rec.word);
        c.next();
    }
    Ok(rec)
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

/// The `i2c: { <bus>: { mode: .., rise_time_max: .. } }` section: the bus speed limit of 7.5 E10.
fn i2c_section(c: &mut Cursor<'_>, f: &mut Facet) -> Result<(), Failure> {
    record(c, |c, bus| {
        let mut rec = I2cBus::default();
        record(c, |c, key| {
            let from = c.mark();
            c.skip_until(&[",", "}"]);
            match key {
                "mode" => rec.mode = c.slice(from),
                "rise_time_max" => rec.rise_time_max = c.slice(from),
                _ => {}
            }
            Ok(())
        })?;
        f.i2c.insert(bus.to_owned(), rec);
        Ok(())
    })
}

/// `pins:` or `positions:` of a facet; only `pins:` rows have their `role` word read.
fn pin_section(c: &mut Cursor<'_>, f: &mut Facet, check_role: bool) -> Result<(), Failure> {
    f.pins = pin_rows(
        c,
        &mut f.pads,
        &mut f.pin_attrs,
        &mut f.pad_joins,
        check_role,
    )?;
    Ok(())
}

/// The text of one value of `i2c_target`, up to the next `,` or `}`.
fn i2c_text(c: &mut Cursor<'_>) -> (Pos, String) {
    let at = c.pos();
    let from = c.mark();
    c.skip_until(&[",", "}"]);
    (at, c.slice(from).replace(' ', ""))
}

fn i2c_syntax(at: &Pos, facet: &str, what: &str, text: &str) -> Failure {
    let note = format!("`i2c_target.{what}` of facet `{facet}` is not allowed as `{text}`");
    Failure::user_note("R10201", at, note)
}

/// `addr`: a `0x` literal, at most 0x7F.
fn i2c_addr(c: &mut Cursor<'_>, facet: &str) -> Result<u32, Failure> {
    let (at, text) = i2c_text(c);
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .ok_or_else(|| i2c_syntax(&at, facet, "addr", &text))?;
    let n = u64::from_str_radix(digits, 16).map_err(|_| i2c_syntax(&at, facet, "addr", &text))?;
    match u32::try_from(n) {
        Ok(a) if u64::from(a) <= I2C_ADDR_MAX => Ok(a),
        _ => Err(facet_value_out_of_range(
            &at,
            facet,
            ("i2c_target", "addr"),
            &text,
            "0x00..=0x7F",
        )),
    }
}

/// One `strap` weight: a whole number of at least 1.
fn i2c_weight(c: &mut Cursor<'_>, facet: &str, pin: &str) -> Result<u32, Failure> {
    let (at, text) = i2c_text(c);
    let field = format!("strap.{pin}");
    let n = text
        .parse::<i64>()
        .map_err(|_| i2c_syntax(&at, facet, &field, &text))?;
    match u32::try_from(n) {
        Ok(w) if w >= 1 => Ok(w),
        _ => Err(facet_value_out_of_range(
            &at,
            facet,
            ("i2c_target", &field),
            &text,
            "1..=127",
        )),
    }
}

/// `i2c_target: { addr: 0x28, strap: { a0: 1 } }`: the address and what each strap pin adds when
/// held high; E16 reads the strap pins, E10 the address (decisions N14-L919, N14-L909).
fn i2c_target(c: &mut Cursor<'_>, f: &mut Facet) -> Result<(), Failure> {
    let mut t = I2cTarget::default();
    let mut addr_at = None;
    record(c, |c, k| {
        match k {
            "addr" => {
                addr_at = Some(c.pos());
                t.addr = i2c_addr(c, &f.name)?;
            }
            "strap" if c.peek() == "{" => record(c, |c, pin| {
                let w = i2c_weight(c, &f.name, pin)?;
                t.strap.insert(pin.to_owned(), w);
                Ok(())
            })?,
            "strap" => {
                let (at, text) = i2c_text(c);
                return Err(i2c_syntax(&at, &f.name, "strap", &text));
            }
            _ => c.skip_until(&[",", "}"]),
        }
        Ok(())
    })?;
    let top = t.strap.values().fold(u64::from(t.addr), |sum, w| {
        sum.saturating_add(u64::from(*w))
    });
    if let (true, Some(at)) = (top > I2C_ADDR_MAX, addr_at) {
        return Err(facet_value_out_of_range(
            &at,
            &f.name,
            ("i2c_target", "addr"),
            &format!("{top:#04x}"),
            "0x00..=0x7F",
        ));
    }
    f.i2c_target = Some(t);
    Ok(())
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
                "class" => {
                    let at = c.pos();
                    let class = c.word()?;
                    if !CLASSES.contains(&class) {
                        let note = format!(
                            "facet class `{class}` is not in the class list of 7.3b; write one of {}, or `ic` for a part of no listed class",
                            CLASSES.join(", ")
                        );
                        return Err(Failure::user_note("R10201", &at, note));
                    }
                    class.clone_into(&mut f.class);
                }
                "package" => c.next().trim_matches('"').clone_into(&mut f.package),
                "footprint" => f.footprint = Some(c.next().trim_matches('"').to_owned()),
                "pins" | "positions" => pin_section(c, &mut f, key == "pins")?,
                "i2c_target" if c.peek() == "{" => i2c_target(c, &mut f)?,
                "paths" => f.paths = path_rows(c)?,
                "elements" if c.peek() == "[" => f.elements = element_list(c)?,
                "logic" => logic_rows(c, &mut f.logic)?,
                "mech_pads" => f.mech_pads = c.word_list()?,
                "v_ref" => c.peek().clone_into(&mut f.v_ref),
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
                "i2c" if c.peek() == "{" => i2c_section(c, &mut f)?,
                "spi" if c.peek() == "{" => spi_section(c, &mut f)?,
                "debug" => f.debug = keys(c)?,
                "power_states" => power_state_rows(c, &mut f)?,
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
