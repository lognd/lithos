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

mod transfer;

pub use transfer::{ChainBand, ChainMap, ChainTransfer};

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
    identity: Option<Identity>,
    /// The distinct `sysclk` values of the MCU's `run`-state rows (decision N14-Q284).
    sysclk: Vec<Exact>,
    /// The MCU pins on nets of the board that are bound to a timer channel.
    timer_pins: Vec<TimerPin>,
    /// The MCU pin each net is wired to, as `(net, pin)`, whatever the net's function.
    mcu_pins: Vec<(Symbol, Symbol)>,
    /// Every net of the carry.
    nets: Vec<Symbol>,
    /// Every `port` and every rail of the carry: the other names a test `drive`s or reads.
    other_names: Vec<Symbol>,
    /// The gate and PWM input nets of each channel of each bridge (cuprite 7.12, N14-C153).
    roles: Vec<ChannelRole>,
    /// The sense chains of the board and the H rows each leaves unrun (cuprite 7.5, D8).
    chains: Vec<SenseChain>,
    /// The bus edge times the carry states per I2C instance (`i2c_bus`, N14-L471 follow-up).
    i2c_bus: Vec<I2cBus>,
    fact_base: FactBase,
}

/// The edge times of the bus wired to one I2C instance: the optional `i2c_bus.<name>` carry field.
/// A time the carry does not state is `None`; the I2C claim refuses it by name (fail closed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I2cBus {
    /// The instance, `i2c1`.
    pub name: Symbol,
    /// `rise:` in seconds, as stated.
    pub rise: Option<Exact>,
    /// `fall:` in seconds, as stated.
    pub fall: Option<Exact>,
}

/// The board identity source the carry states (quartzite 16.2, N14-L441).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identity {
    /// `identity: { strap: { pins, levels } }`: the pins, as (port, bit), and the level each reads at
    /// a good board (`true` high). The board carries no pull; an external resistor sets the level.
    Strap {
        /// The strap pins in the order written.
        pins: Vec<(Symbol, u8)>,
        /// The expected level of each pin.
        levels: Vec<bool>,
    },
    /// Any other source (`otp`, `level`): not built.
    Other(Symbol),
}

/// One `sense_chain` of the board netlist: the ADC channel it ends on and the H rows not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenseChain {
    /// The chain name, `i_a`.
    pub name: Symbol,
    /// The ADC block and channel as written, `adc1` and `1`.
    pub adc_block: Symbol,
    /// The channel number, `1` of `adc1.ch(1)`.
    pub adc_channel: u8,
    /// The MCU pin the chain ends on.
    pub pin: Symbol,
    /// The H rows of cuprite 7.5 the chain was not checked against, `h1`.
    pub unchecked: Vec<Symbol>,
    /// The transfer fields of cuprite 7.5 (D14); each is absent when the carry lacks it.
    pub transfer: ChainTransfer,
}

/// An MCU pin bound `as tim<N>.ch<M>[n]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TimerPin {
    pub(crate) net: Symbol,
    pub(crate) pin: Symbol,
    pub(crate) port: Symbol,
    pub(crate) bit: u8,
    /// The function, `tim1.ch1n`.
    pub(crate) function: Symbol,
}

/// The nets of one side of one channel of a driver instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChannelRole {
    /// The bridge or chopper instance.
    pub(crate) instance: Symbol,
    /// `gate_hi[i]` or `gate_lo[i]`.
    pub(crate) gates: Vec<Symbol>,
    /// The net of `pwm_hi[i]` or `pwm_lo[i]`.
    pub(crate) pwm: Option<Symbol>,
}

/// The timer, channel and complement of a function `tim1.ch1n`.
pub(crate) fn timer_function(f: &str) -> Option<(&str, u8, bool)> {
    let (timer, ch) = f.split_once('.')?;
    if !timer.starts_with("tim") {
        return None;
    }
    let ch = ch.strip_prefix("ch")?;
    let (ch, complement) = ch.strip_suffix('n').map_or((ch, false), |c| (c, true));
    Some((timer, ch.parse().ok()?, complement))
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

// frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
// frob:accept DUP004 because="seconds and hz parse a unit suffix of one leaf; they differ in the suffix set and the divisor"
/// A time leaf (`300ns`, `1us`, `1ms`, `1s`) in seconds.
fn seconds(text: &str) -> Option<Exact> {
    let (num, den) = if let Some(n) = text.strip_suffix("ns") {
        (n, 1_000_000_000)
    } else if let Some(n) = text.strip_suffix("us") {
        (n, 1_000_000)
    } else if let Some(n) = text.strip_suffix("ms") {
        (n, 1_000)
    } else {
        (text.strip_suffix('s')?, 1)
    };
    Exact::from_decimal(num)
        .ok()?
        .checked_div(&Exact::from_int(den))
        .ok()
}

/// `i2c_bus.<name>.{rise,fall}`: the optional bus edge times (absent on a carry that states none).
/// Any key but `rise` and `fall`, and any time that is no `<n>ns|us|ms|s`, is `Unsupported`.
fn i2c_buses(v: &BTreeMap<String, Value>) -> Result<Vec<I2cBus>, FrontFailure> {
    let Some(buses) = v.get("i2c_bus") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (name, b) in map(buses, "i2c_bus")? {
        let b = map(b, "i2c_bus")?;
        if let Some(k) = b.keys().find(|k| *k != "rise" && *k != "fall") {
            return Err(unsupported(format!(
                "board_netlist field i2c_bus.{name}.{k}"
            )));
        }
        let time = |key: &str| -> Result<Option<Exact>, FrontFailure> {
            let Some(x) = b.get(key) else {
                return Ok(None);
            };
            let text = word(x, "i2c_bus")?;
            seconds(text).map(Some).ok_or_else(|| {
                unsupported(format!(
                    "board_netlist field i2c_bus.{name}.{key} `{text}` (a time like 300ns)"
                ))
            })
        };
        out.push(I2cBus {
            name: Symbol::new(name.as_str()),
            rise: time("rise")?,
            fall: time("fall")?,
        });
    }
    Ok(out)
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

/// The MCU member of a net when it is bound to a timer channel on a pin the facts state.
fn timer_pin(net: &str, n: &Value, mcu: &str, facts: &FactDb) -> Option<TimerPin> {
    let Some(Value::List(members)) = n.as_map()?.get("members") else {
        return None;
    };
    let prefix = format!("{mcu}.");
    members.iter().find_map(|m| {
        let m = m.as_map()?;
        let pin = m.get("pin")?.as_leaf()?.text().strip_prefix(&prefix)?;
        let function = m.get("as")?.as_leaf()?.text();
        timer_function(function)?;
        let (port, bit) = port_and_bit(pin, facts)?;
        Some(TimerPin {
            net: Symbol::new(net),
            pin: Symbol::new(pin),
            port,
            bit,
            function: Symbol::new(function),
        })
    })
}

/// The MCU pin a net is wired to: the `pin` of its member that names the MCU.
fn mcu_pin(net: &str, n: &Value, mcu: &str) -> Option<(Symbol, Symbol)> {
    let Some(Value::List(members)) = n.as_map()?.get("members") else {
        return None;
    };
    let prefix = format!("{mcu}.");
    members.iter().find_map(|m| {
        let pin = m
            .as_map()?
            .get("pin")?
            .as_leaf()?
            .text()
            .strip_prefix(&prefix)?;
        Some((Symbol::new(net), Symbol::new(pin)))
    })
}

// frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
/// A net name or a list of net names.
fn names(v: &Value) -> Vec<Symbol> {
    match v {
        Value::List(l) => l
            .iter()
            .filter_map(|x| x.as_leaf().map(|l| Symbol::new(l.text())))
            .collect(),
        x => x
            .as_leaf()
            .map(|l| Symbol::new(l.text()))
            .into_iter()
            .collect(),
    }
}

// frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
/// `roles.<inst>.gate_hi[i]` / `gate_lo[i]` with the matching `pwm_hi[i]` / `pwm_lo[i]` net.
fn channel_roles(v: &BTreeMap<String, Value>) -> Result<Vec<ChannelRole>, FrontFailure> {
    let Some(roles) = v.get("roles") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (inst, rows) in map(roles, "roles")? {
        let rows = map(rows, "roles")?;
        for (key, gates) in rows {
            let Some(side) = key.strip_prefix("gate_") else {
                continue;
            };
            let pwm = rows
                .get(&format!("pwm_{side}"))
                .and_then(|p| names(p).into_iter().next());
            out.push(ChannelRole {
                instance: Symbol::new(inst.as_str()),
                gates: names(gates),
                pwm,
            });
        }
    }
    Ok(out)
}

/// `sense_chain.<name>`: its `adc` stage and the `unchecked` list (absent on an older carry).
fn sense_chains(v: &BTreeMap<String, Value>) -> Result<Vec<SenseChain>, FrontFailure> {
    let Some(chains) = v.get("sense_chain") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (name, c) in map(chains, "sense_chain")? {
        let c = map(c, "sense_chain")?;
        let adc = map(field(c, "adc", name)?, "sense_chain.adc")?;
        let channel = word(field(adc, "channel", name)?, "sense_chain.adc.channel")?;
        out.push(SenseChain {
            name: Symbol::new(name.as_str()),
            adc_block: Symbol::new(word(field(adc, "block", name)?, "sense_chain.adc.block")?),
            adc_channel: channel
                .parse()
                .map_err(|_| unsupported(format!("adc channel {channel}")))?,
            pin: Symbol::new(word(field(adc, "pin", name)?, "sense_chain.adc.pin")?),
            unchecked: names(field(c, "unchecked", name)?),
            transfer: transfer::read(name, c)?,
        });
    }
    Ok(out)
}

/// The distinct core clocks of the MCU's `run`-state rows (decision N14-Q284).
fn run_clocks(v: &BTreeMap<String, Value>, mcu: &str) -> Result<Vec<Exact>, FrontFailure> {
    let mut out: Vec<Exact> = Vec::new();
    let Some(modes) = v.get("power_modes") else {
        return Ok(out);
    };
    for m in map(modes, "power_modes")?.values() {
        let Some(on_mcu) = map(m, "power_modes")?.get(mcu) else {
            continue;
        };
        let on_mcu = map(on_mcu, "power_modes")?;
        let state = word(field(on_mcu, "state", "power_modes")?, "state")?;
        let Some(s) = on_mcu.get("sysclk").filter(|_| state == "run") else {
            continue;
        };
        let t = word(s, "sysclk")?;
        let Some(f) = hz(t) else {
            return Err(unsupported(format!("sysclk spelling {t}")));
        };
        if !out.contains(&f) {
            out.push(f);
        }
    }
    Ok(out)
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

/// The identity source of the carry: `None` for `none` or no key.
fn identity_source(
    v: Option<&Value>,
    (mcu, subject): (&str, &str),
    facts: &FactDb,
) -> Result<Option<Identity>, FrontFailure> {
    let Some(x) = v else { return Ok(None) };
    let Some(m) = x.as_map() else {
        return Ok(None);
    };
    let Some(strap) = m.get("strap") else {
        let kind = m.keys().next().map_or("identity", String::as_str);
        return Ok(Some(Identity::Other(Symbol::new(kind))));
    };
    let strap = map(strap, "identity.strap")?;
    let (Some(Value::List(pins)), Some(Value::List(levels))) =
        (strap.get("pins"), strap.get("levels"))
    else {
        return Err(unsupported(
            "identity.strap without `pins` and `levels` lists",
        ));
    };
    if pins.len() != levels.len() {
        return Err(unsupported(
            "identity.strap: `pins` and `levels` differ in length",
        ));
    }
    let prefix = format!("{mcu}.");
    let mut out = Vec::new();
    for p in pins {
        let text = word(p, "identity.strap.pins")?;
        let resolved = text
            .strip_prefix(&prefix)
            .and_then(|pin| port_and_bit(pin, facts));
        let Some(pb) = resolved else {
            return Err(FrontFailure::User(vec![hardware_absent(
                text,
                "part",
                facts.part().as_str(),
                &format!("strap pin {text}"),
                subject,
                (
                    "no `pins` record of the part facet",
                    "strap a pin the part facet's `pins` record states",
                ),
            )]));
        };
        out.push(pb);
    }
    let levels = levels
        .iter()
        .map(|l| match word(l, "identity.strap.levels")? {
            "high" => Ok(true),
            "low" => Ok(false),
            o => Err(unsupported(format!("strap level {o}"))),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(Identity::Strap { pins: out, levels }))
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
    let (mut timer_pins, mut all_nets) = (Vec::new(), Vec::new());
    let mut mcu_pins = Vec::new();
    if let Some(nets) = v.get("nets") {
        for (net, n) in map(nets, "nets")? {
            all_nets.push(Symbol::new(net.as_str()));
            timer_pins.extend(timer_pin(net, n, mcu, facts));
            mcu_pins.extend(mcu_pin(net, n, mcu));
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
    let mut other_names = Vec::new();
    for key in ["ports", "rails"] {
        if let Some(m) = v.get(key) {
            for name in map(m, key)?.keys() {
                other_names.push(Symbol::new(name.as_str()));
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
    let identity_src = identity_source(v.get("identity"), (mcu, subject), facts)?;
    let sysclk = run_clocks(&v, mcu)?;
    let roles = channel_roles(&v)?;
    let chains = sense_chains(&v)?;
    let i2c_bus = i2c_buses(&v)?;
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
        identity: identity_src,
        sysclk,
        timer_pins,
        mcu_pins,
        nets: all_nets,
        other_names,
        roles,
        chains,
        i2c_bus,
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
    /// The identity source the carry states; `None` for `identity: none`.
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::a_strap_identity_binds_its_pins_and_levels
    pub fn identity(&self) -> Option<&Identity> {
        self.identity.as_ref()
    }
    /// The core clock of the MCU in Hz: the `sysclk` of its `run`-state rows (decision
    /// N14-Q284); `None` when they state none, and the reset clock then runs.
    ///
    /// # Errors
    /// `FrontDefect::Unsupported` when the rows state two or more values.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_board_binding_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level
    pub fn sysclk_hz(&self) -> Result<Option<Exact>, FrontFailure> {
        match self.sysclk.as_slice() {
            [] => Ok(None),
            [one] => Ok(Some(one.clone())),
            _ => Err(unsupported("a board with two or more run core clocks")),
        }
    }

    /// Whether the MCU has a pin named `name` on some net of the board (`PA5` names `pa5`).
    pub(crate) fn has_mcu_pin(&self, name: &str) -> bool {
        self.mcu_pins
            .iter()
            .any(|(_, pin)| pin.as_str().eq_ignore_ascii_case(name))
    }

    /// The MCU pin a net is wired to, whatever the net's function.
    pub(crate) fn mcu_pin(&self, net: &Symbol) -> Option<&Symbol> {
        for (n, pin) in &self.mcu_pins {
            if n == net {
                return Some(pin);
            }
        }
        None
    }

    /// The timer pins of the MCU.
    pub(crate) fn timer_pins(&self) -> &[TimerPin] {
        &self.timer_pins
    }

    /// Whether the carry has a net of this name.
    pub(crate) fn is_net(&self, net: &Symbol) -> bool {
        self.nets.contains(net)
    }

    /// Whether the board has a name a test may `drive` or read as `board.<name>`: a net, a
    /// `port`, a rail or a sense chain of the carry (quartzite 28.4, N14-L469).
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_test_name_check_signatures_are_the_frozen_ones
    pub fn has_name(&self, name: &Symbol) -> bool {
        self.nets.contains(name)
            || self.other_names.contains(name)
            || self.chains.iter().any(|c| c.name == *name)
    }

    // frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
    /// Every name [`Board::has_name`] accepts, sorted and without repeats.
    pub fn names(&self) -> Vec<Symbol> {
        let mut v: Vec<Symbol> = self
            .nets
            .iter()
            .chain(&self.other_names)
            .cloned()
            .chain(self.chains.iter().map(|c| c.name.clone()))
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// The edge times the carry states for the bus of I2C instance `name`; `None` when it states no
    /// `i2c_bus.<name>` (the I2C claim refuses that by name).
    pub fn i2c_bus(&self, name: &Symbol) -> Option<&I2cBus> {
        self.i2c_bus.iter().find(|b| b.name == *name)
    }

    /// The sense chains of the board.
    pub fn sense_chains(&self) -> &[SenseChain] {
        &self.chains
    }

    /// `sense_chain.<chain>.<row>` for each H row a chain was not checked against (D8).
    pub fn unchecked_rows(&self) -> Vec<String> {
        let rows = self.chains.iter().flat_map(|c| {
            c.unchecked
                .iter()
                .map(move |r| format!("sense_chain.{}.{}", c.name, r))
        });
        rows.collect()
    }

    /// The driver channels of the bridges and choppers.
    pub(crate) fn roles(&self) -> &[ChannelRole] {
        &self.roles
    }
}
