//! Stage 0: the board carry joined with the facts of the part it mounts (cuprite 7.12; package WP-F1).
//!
//! Reads the `---values` fields of `BoardNetlist@1` that decision N14-Q247 lists: `parts`, `nets`,
//! `unused`, `boot`, `identity`, `power_modes`. Any other spelling of a read field is
//! [`FrontDefect::Unsupported`] naming it, never a silent accept.
//!
//! The port and bit of a pin come from the part's `pins` record (16.1b) through the crate-private
//! `FactDb::pin`, and the port must be a peripheral of the facts.
//!
//! The carry's MCU identity (`lib.st.stm32g474ceu6`) matches the facet when the facet's `part:`
//! entry states it ([`FactDb::is_for`], decision N14-Q256; IC-QZ bump ~QN4FGE8).

use std::collections::BTreeMap;

use regolith_carry::{Carry, Value};
use regolith_diag::{Diagnostic, Symbol};
use regolith_num::Exact;
use regolith_tir::FactBase;
use regolith_units::UnitTable;

use crate::facts::FactDb;
use crate::types::{FrontDefect, FrontFailure, PinFact, PinRole, UnusedMode};

/// The carry kind a board binding reads.
const KIND: &str = "BoardNetlist@1";

/// An accepted `BoardNetlist@1` carry bound to the alias of its `use` line.
#[derive(Debug, Clone)]
pub struct Board {
    alias: Symbol,
    mcu: Symbol,
    mcu_identity: Symbol,
    pins: Vec<PinFact>,
    /// Nets on the MCU whose type or role is not built, with the construct.
    unbuilt: Vec<(Symbol, String)>,
    /// Nets on a pin the part facts do not state, with the refusal.
    refused: Vec<(Symbol, Vec<Diagnostic>)>,
    unused: Option<UnusedMode>,
    unconnected: Vec<Symbol>,
    has_identity: bool,
    sysclk: Vec<(Symbol, Exact)>,
    fact_base: FactBase,
}

fn unsupported(what: impl Into<String>) -> FrontFailure {
    FrontFailure::Defect(FrontDefect::Unsupported(what.into()))
}

/// `Q07009 hardware_absent`: `<name>: <layer> <owner> has no <thing> (source <carry>); present on
/// <where>; <fix>`.
fn hardware_absent(
    name: &str,
    layer: &str,
    owner: &str,
    thing: &str,
    source: &str,
    (place, fix): (&str, &str),
) -> Diagnostic {
    Diagnostic::new("Q07009".parse().expect("a registered literal code"))
        .arg("name", name.to_owned())
        .arg("layer", layer.to_owned())
        .arg("owner", owner.to_owned())
        .arg("thing", thing.to_owned())
        .arg("file or carry", source.to_owned())
        .arg("where, if known", place.to_owned())
        .arg("spelling that works here", fix.to_owned())
        .witness("name", name.to_owned())
}

type Fields<'a> = &'a BTreeMap<String, Value>;

fn map<'a>(v: &'a Value, what: &str) -> Result<Fields<'a>, FrontFailure> {
    v.as_map()
        .ok_or_else(|| unsupported(format!("board_netlist field {what} not a map")))
}

fn word<'a>(v: &'a Value, what: &str) -> Result<&'a str, FrontFailure> {
    v.as_leaf()
        .map(regolith_carry::Leaf::text)
        .ok_or_else(|| unsupported(format!("board_netlist field {what} not a leaf")))
}

fn field<'a>(m: Fields<'a>, key: &str, what: &str) -> Result<&'a Value, FrontFailure> {
    m.get(key)
        .ok_or_else(|| unsupported(format!("board_netlist field {what}.{key} absent")))
}

/// A frequency leaf (`170MHz`, `1kHz`, `32768Hz`) in Hz.
fn hz(text: &str) -> Option<Exact> {
    let (num, scale) = if let Some(n) = text.strip_suffix("GHz") {
        (n, 1_000_000_000)
    } else if let Some(n) = text.strip_suffix("MHz") {
        (n, 1_000_000)
    } else if let Some(n) = text.strip_suffix("kHz") {
        (n, 1_000)
    } else {
        (text.strip_suffix("Hz")?, 1)
    };
    Exact::from_decimal(num)
        .ok()?
        .checked_mul(&Exact::from_int(scale))
        .ok()
}

/// The port peripheral and bit of a pin of the part's `pins` record.
fn port_and_bit(pin: &str, facts: &FactDb) -> Option<(Symbol, u8)> {
    let (port, bit) = facts.pin(&Symbol::new(pin))?;
    facts.peripheral(port)?;
    Some((port.clone(), bit))
}

/// The program's MCU: the one part of class `mcu` that the `boot` map names (7.12).
fn find_mcu<'a>(v: Fields<'a>, subject: &str) -> Result<(&'a str, &'a str), FrontFailure> {
    let parts = map(field(v, "parts", "values")?, "parts")?;
    let boot = map(field(v, "boot", "values")?, "boot")?;
    let mut mcus = Vec::new();
    for (name, p) in parts {
        let p = map(p, &format!("parts.{name}"))?;
        if word(field(p, "class", &format!("parts.{name}"))?, "class")? == "mcu"
            && boot.contains_key(name)
        {
            let id = word(field(p, "identity", &format!("parts.{name}"))?, "identity")?;
            mcus.push((name.as_str(), id));
        }
    }
    match mcus.as_slice() {
        [one] => Ok(*one),
        [] => Err(FrontFailure::User(vec![hardware_absent(
            subject,
            "board",
            subject,
            "mcu part named by boot",
            subject,
            (
                "no part of this carry",
                "name the board's MCU part under `boot` in the board netlist",
            ),
        )])),
        _ => Err(unsupported("board_netlist with two mcu parts in boot")),
    }
}

/// The MCU's member of one net, joined with the part facts.
fn bind_net(
    net: &str,
    n: &Value,
    mcu: &str,
    subject: &str,
    facts: &FactDb,
) -> Result<Option<PinFact>, FrontFailure> {
    let what = format!("nets.{net}");
    let n = map(n, &what)?;
    let Value::List(members) = field(n, "members", &what)? else {
        return Err(unsupported(format!(
            "board_netlist field {what}.members not a list"
        )));
    };
    let prefix = format!("{mcu}.");
    let mut on_mcu = Vec::new();
    for m in members {
        let m = map(m, &what)?;
        let pin = word(field(m, "pin", &what)?, "pin")?;
        if let Some(p) = pin.strip_prefix(&prefix) {
            on_mcu.push((p, m));
        }
    }
    let (pin, m) = match on_mcu.as_slice() {
        [] => return Ok(None),
        [one] => *one,
        _ => {
            return Err(unsupported(format!(
                "net {net} with two members on the mcu"
            )));
        }
    };
    match word(field(n, "type", &what)?, "type")? {
        "push_pull" => {}
        t => return Err(unsupported(format!("net type {t}"))),
    }
    let role = match m.get("as").map(|v| word(v, "as")).transpose()? {
        Some("gpio.out") => PinRole::GpioOut,
        Some(r) => return Err(unsupported(format!("pin role {r}"))),
        None => return Err(unsupported(format!("net {net}: mcu member without as"))),
    };
    let active_high = match m.get("active").map(|v| word(v, "active")).transpose()? {
        None | Some("high") => true,
        Some("low") => false,
        Some(a) => return Err(unsupported(format!("pin active {a}"))),
    };
    let safe_high = match n.get("safe") {
        None => None,
        Some(s) => match word(field(map(s, "safe")?, "off", &what)?, "off")? {
            "low" => Some(false),
            "high" => Some(true),
            o => return Err(unsupported(format!("net safe off {o}"))),
        },
    };
    let Some((port, bit)) = port_and_bit(pin, facts) else {
        return Err(FrontFailure::User(vec![hardware_absent(
            &format!("{mcu}.{pin}"),
            "part",
            facts.part().as_str(),
            &format!("pin {pin}"),
            subject,
            (
                "no `pins` record of the part facet",
                "wire the net to a pin the part facet's `pins` record states",
            ),
        )]));
    };
    Ok(Some(PinFact {
        net: Symbol::new(net),
        pin: Symbol::new(pin),
        port,
        bit,
        role,
        active_high,
        safe_high,
    }))
}

/// The pins of `mcu` that the board lists `nc`.
fn own_nc(v: &BTreeMap<String, Value>, mcu: &str) -> Result<Vec<Symbol>, FrontFailure> {
    let pins = match v.get("nc") {
        None => return Ok(Vec::new()),
        Some(Value::List(pins)) => pins,
        Some(_) => return Err(unsupported("an `nc` that is no list".to_owned())),
    };
    let mut own = Vec::new();
    for p in pins {
        let pin = word(p, "nc")?;
        if pin.split_once('.').is_some_and(|(part, _)| part == mcu) {
            own.push(Symbol::new(pin));
        }
    }
    Ok(own)
}

/// Bind an accepted carry: find the program's MCU and join each of its pins with the part facts.
///
/// # Errors
/// [`FrontFailure::User`] with `Q07009 hardware_absent` or `Q03501 pin_role_unavailable`;
/// `FrontDefect::Unsupported` for a carry field outside the slice subset.
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
pub fn bind_board(alias: &Symbol, carry: &Carry, facts: &FactDb) -> Result<Board, FrontFailure> {
    // Acceptance first (lithos 4.8, IC-TIR `FactBase::load`): the carry is printed and read
    // back through the kernel's acceptance matrix, so one built or changed in memory meets the
    // file's refusals (row 81). The fact base is kept for stage 2 (decision N14-L414).
    let units = UnitTable::core().map_err(|e| {
        FrontFailure::Defect(FrontDefect::Internal(format!("core unit table: {e}")))
    })?;
    let fact_base =
        FactBase::load(std::slice::from_ref(carry), &units, None).map_err(FrontFailure::User)?;
    if carry.kind() != KIND {
        return Err(unsupported(format!("board carry kind {}", carry.kind())));
    }
    let subject = carry.subject();
    let Some(values) = carry.values() else {
        return Err(unsupported("board_netlist without ---values"));
    };
    let v: BTreeMap<String, Value> = values.iter().map(|(k, x)| (k.clone(), x.clone())).collect();
    let (mcu, identity) = find_mcu(&v, subject)?;
    if !facts.is_for(&Symbol::new(identity)) {
        return Err(FrontFailure::User(vec![hardware_absent(
            mcu,
            "part",
            facts.part().as_str(),
            &format!("facet for {identity}"),
            subject,
            (
                "no facet of this fact set",
                &format!("list the facet whose `part:` entry names {identity} in the fact list"),
            ),
        )]));
    }
    let (mut pins, mut unbuilt, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(nets) = v.get("nets") {
        for (net, n) in map(nets, "nets")? {
            match bind_net(net, n, mcu, subject, facts) {
                Ok(p) => pins.extend(p),
                // A net the program does not name adds nothing to the image; naming it is
                // refused with what is missing.
                Err(FrontFailure::Defect(FrontDefect::Unsupported(what))) => {
                    unbuilt.push((Symbol::new(net.as_str()), what));
                }
                Err(FrontFailure::User(d)) => refused.push((Symbol::new(net.as_str()), d)),
                Err(e) => return Err(e),
            }
        }
    }
    let unused = match v.get("unused") {
        None => None,
        Some(u) => match map(u, "unused")?
            .get(mcu)
            .map(|x| word(x, "unused"))
            .transpose()?
        {
            None => None,
            Some("analog") => Some(UnusedMode::Analog),
            Some("pull_down") => Some(UnusedMode::PullDown),
            Some("drive_low") => Some(UnusedMode::DriveLow),
            Some(o) => return Err(unsupported(format!("unused mode {o}"))),
        },
    };
    let unconnected = own_nc(&v, mcu)?;
    // `none`, or a source written as a map (`{ strap: .. }`, decision N14-L441).
    let has_identity = match v.get("identity") {
        None => false,
        Some(x) if x.as_map().is_some() => true,
        Some(x) => word(x, "identity")? != "none",
    };
    let mut sysclk = Vec::new();
    if let Some(modes) = v.get("power_modes") {
        for (mode, m) in map(modes, "power_modes")? {
            let Some(on_mcu) = map(m, "power_modes")?.get(mcu) else {
                continue;
            };
            if let Some(s) = map(on_mcu, "power_modes")?.get("sysclk") {
                let t = word(s, "sysclk")?;
                let Some(f) = hz(t) else {
                    return Err(unsupported(format!("sysclk spelling {t}")));
                };
                sysclk.push((Symbol::new(mode.as_str()), f));
            }
        }
    }
    Ok(Board {
        alias: alias.clone(),
        mcu: Symbol::new(mcu),
        mcu_identity: Symbol::new(identity),
        pins,
        unbuilt,
        refused,
        unused,
        unconnected,
        has_identity,
        sysclk,
        fact_base,
    })
}

impl Board {
    /// The IC-TIR fact base that holds the accepted board carry, as carry 0; stage 2 passes it
    /// to `resolve_and_type` (decision N14-L414).
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::the_board_fact_base_resolves_its_use_line
    pub fn fact_base(&self) -> &FactBase {
        &self.fact_base
    }
    /// The alias of the `use` line.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn alias(&self) -> &Symbol {
        &self.alias
    }
    /// The instance name of the program's MCU on the board, `u2`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn mcu(&self) -> &Symbol {
        &self.mcu
    }
    /// The part identity of the MCU, `lib.st.stm32g474ceu6`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn mcu_identity(&self) -> &Symbol {
        &self.mcu_identity
    }
    /// The MCU's member of a net, `board.<net>`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn pin(&self, net: &Symbol) -> Option<&PinFact> {
        self.pins.iter().find(|p| &p.net == net)
    }
    /// What is not built about a net the MCU is on, which [`Board::pin`] therefore omits.
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::a_net_of_an_unbuilt_kind_is_refused_only_where_it_is_named
    pub fn unbuilt(&self, net: &Symbol) -> Option<&str> {
        self.unbuilt
            .iter()
            .find(|(n, _)| n == net)
            .map(|(_, what)| what.as_str())
    }
    /// The refusal of a net wired to a pin the part facts do not state, raised where the
    /// program names the net.
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::a_pin_the_facts_do_not_state_is_refused_only_where_it_is_named
    pub fn refused(&self, net: &Symbol) -> Option<&[Diagnostic]> {
        self.refused
            .iter()
            .find(|(n, _)| n == net)
            .map(|(_, d)| d.as_slice())
    }
    /// The MCU pins the board lists `nc`.
    pub(crate) fn unconnected(&self) -> &[Symbol] {
        &self.unconnected
    }

    /// The board's `unused <mcu>: <mode>;` line.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn unused(&self) -> Option<UnusedMode> {
        self.unused
    }
    /// Whether the carry states a board identity (`identity` other than `none`).
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn has_identity(&self) -> bool {
        self.has_identity
    }
    /// The core clock of the MCU in a power mode, in Hz.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn sysclk_hz(&self, mode: &Symbol) -> Option<Exact> {
        self.sysclk
            .iter()
            .find(|(m, _)| m == mode)
            .map(|(_, f)| f.clone())
    }
}
