//! `SenseChain@1`, transfer layer (cuprite 7.5, decisions D8 and D14): the scale, zero and error
//! terms of a chain, as arithmetic on facet rows. No H row feeds a field here; a facet row that is
//! absent leaves the fields that need it absent, and a reader that needs one refuses.
//!
//! Shape of a chain row (all numbers exact, CN):
//! - `bits`, `rails` (the counts the amplifier keeps linear), `unit` (`A` or `V`),
//! - `map`: one entry per gain the facet lists (`fixed` when the chain has no gain stage), each
//!   `{ gain_err, lsb, noise_floor, offset, range, scale, zero }`; `scale` and `zero` are
//!   `{ hi, lo, nom }` in `<unit>/count` and `<unit>`.
//! - `gain_reset`: the reset gain of a register-sourced gain.

use std::collections::BTreeMap;

use cuprite_front::{Chain, Facet, Stage};
use regolith_carry::Value;
use regolith_num::Exact;
use regolith_units::UnitTable;

use crate::generic::Generic;
use crate::netlist::{Pins, leaf, map};

/// A band of an exact quantity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Band {
    pub(crate) lo: Exact,
    pub(crate) nom: Exact,
    pub(crate) hi: Exact,
}

fn ex_int(n: i64) -> Exact {
    Exact::from_int(n)
}

fn ex_plus(a: &Exact, b: &Exact) -> Option<Exact> {
    a.checked_add(b).ok()
}

fn ex_minus(a: &Exact, b: &Exact) -> Option<Exact> {
    a.checked_sub(b).ok()
}

fn ex_times(a: &Exact, b: &Exact) -> Option<Exact> {
    a.checked_mul(b).ok()
}

fn ex_quot(a: &Exact, b: &Exact) -> Option<Exact> {
    a.checked_div(b).ok()
}

fn ex_neg(a: &Exact) -> Option<Exact> {
    ex_minus(&Exact::zero(), a)
}

fn ex_half(a: &Exact) -> Option<Exact> {
    ex_quot(a, &ex_int(2))
}

/// The larger magnitude of the ends of a band.
fn worst(b: &Band) -> Option<Exact> {
    let (lo, hi) = (ex_abs(&b.lo)?, ex_abs(&b.hi)?);
    Some(if lo > hi { lo } else { hi })
}

fn ex_abs(a: &Exact) -> Option<Exact> {
    if a.signum() < 0 {
        ex_neg(a)
    } else {
        Some(a.clone())
    }
}

/// `x` in `base` units of `text` (`1mohm`, `-4mV`, `100kohm`), the number then the unit symbol.
fn quantity(text: &str, base: &str) -> Option<Exact> {
    let text = text.trim();
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '_' | '-' | '+')))
        .unwrap_or(text.len());
    let (number, symbol) = text.split_at(end);
    let units = UnitTable::core().ok()?;
    let want = units.parse_unit(base).ok()?;
    let unit = units.parse_unit(symbol.trim()).ok()?;
    if unit.dim() != want.dim() {
        return None;
    }
    let n = Exact::from_decimal(&number.replace('_', "")).ok()?;
    ex_times(&n, unit.scale())
}

/// A pure number or a percent: `0.5%` is 1/200.
fn ratio(text: &str) -> Option<Exact> {
    let text = text.trim();
    match text.strip_suffix('%') {
        Some(p) => ex_quot(&Exact::from_decimal(p.trim()).ok()?, &ex_int(100)),
        None => Exact::from_decimal(text).ok(),
    }
}

/// A band `lo..=hi`, `x +/- p%`, `x +/- q` or a point `x`, in `base`.
pub(crate) fn band(text: &str, base: &str) -> Option<Band> {
    let text = text.trim();
    if let Some((lo, hi)) = text.split_once("..=") {
        let (lo, hi) = (quantity(lo, base)?, quantity(hi, base)?);
        let nom = ex_half(&ex_plus(&lo, &hi)?)?;
        return Some(Band { lo, nom, hi });
    }
    if let Some((x, t)) = text.split_once("+/-") {
        let nom = quantity(x, base)?;
        let spread = if t.trim().ends_with('%') {
            ex_times(&nom, &ratio(t)?)?
        } else {
            quantity(t, base)?
        };
        let spread = ex_abs(&spread)?;
        return Some(Band {
            lo: ex_minus(&nom, &spread)?,
            hi: ex_plus(&nom, &spread)?,
            nom,
        });
    }
    let x = quantity(text, base)?;
    Some(Band {
        lo: x.clone(),
        nom: x.clone(),
        hi: x,
    })
}

/// The `key: value` rows of a record text `{ k: v, .. }`, split at the commas outside brackets.
pub(crate) fn fields(text: &str) -> Vec<(String, String)> {
    let inner = text
        .trim()
        .strip_prefix('{')
        .and_then(|t| t.strip_suffix('}'))
        .unwrap_or("");
    let (mut out, mut depth, mut start) = (Vec::new(), 0_u32, 0);
    for (i, ch) in inner.char_indices().chain([(inner.len(), ',')]) {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                let piece = &inner[start..i];
                start = i + 1;
                if let Some((k, v)) = piece.split_once(':') {
                    out.push((k.trim().to_owned(), v.trim().to_owned()));
                }
            }
            _ => {}
        }
    }
    out
}

fn row<'a>(rows: &'a [(String, String)], key: &str) -> Option<&'a str> {
    rows.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// The MCU `adc` row: `bits`, `vref` and the input noise in counts.
struct Adc {
    bits: u32,
    vref: Band,
    noise_counts: Exact,
}

fn adc_row(facet: &Facet) -> Result<Adc, String> {
    let rows = fields(facet.rows.get("adc").ok_or("it has no `adc` row")?);
    let bits: u32 = need(&rows, "adc", "bits")?
        .trim()
        .parse()
        .ok()
        .filter(|b| *b <= 24)
        .ok_or("its `adc.bits` is not a count of at most 24")?;
    let vref = need(&rows, "adc", "vref")?;
    let noise = need(&rows, "adc", "noise_counts")?;
    Ok(Adc {
        bits,
        vref: band(vref, "V")
            .ok_or_else(|| format!("its `adc.vref` `{vref}` is not a voltage band"))?,
        noise_counts: ratio(noise)
            .ok_or_else(|| format!("its `adc.noise_counts` `{noise}` is not a number"))?,
    })
}

/// The key `key` of the facet record `row_name`, or the reason it is missing.
fn need<'a>(rows: &'a [(String, String)], row_name: &str, key: &str) -> Result<&'a str, String> {
    row(rows, key).ok_or_else(|| format!("its `{row_name}` row has no `{key}`"))
}

/// The gate driver's `csa` row: its gains, input offset, linear margins and bias.
struct Csa {
    gains: Vec<i64>,
    gain_tol: Exact,
    v_off: Band,
    /// The output swing kept from the low and the high rail.
    v_lin: (Exact, Exact),
    /// The bias point as a fraction of the reference.
    bias: Exact,
}

fn list(text: &str) -> Vec<&str> {
    text.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect()
}

fn csa_row(facet: &Facet) -> Result<Csa, String> {
    let rows = fields(facet.rows.get("csa").ok_or("it has no `csa` row")?);
    let unread = |key: &str| format!("its `csa.{key}` is not in the form the transfer reads");
    let gains = list(need(&rows, "csa", "gains")?)
        .iter()
        .map(|g| g.parse().ok())
        .collect::<Option<Vec<i64>>>()
        .ok_or_else(|| unread("gains"))?;
    let lin = list(need(&rows, "csa", "v_lin")?);
    let bias = match list(need(&rows, "csa", "bias")?).first() {
        Some(&"vref_half") => Exact::ratio(1, 2).map_err(|_| unread("bias"))?,
        _ => return Err(unread("bias")),
    };
    let v_lin = match lin[..] {
        [lo, hi] => (
            quantity(lo, "V").ok_or_else(|| unread("v_lin"))?,
            quantity(hi, "V").ok_or_else(|| unread("v_lin"))?,
        ),
        _ => return Err(unread("v_lin")),
    };
    Ok(Csa {
        gains,
        gain_tol: ratio(need(&rows, "csa", "gain_tol")?).ok_or_else(|| unread("gain_tol"))?,
        v_off: band(need(&rows, "csa", "v_off")?, "V").ok_or_else(|| unread("v_off"))?,
        v_lin,
        bias,
    })
}
/// `r` of a resistor part, in ohm: the `r` row of its facet, or, for an unpicked
/// `generic.resistor`, the band the part states (cuprite 7.12: a sketch part is read over its
/// stated band). The `Err` is the reason there is none, for the note a chain with no map gets.
fn resistance(pins: &Pins, part: &str) -> Result<Band, String> {
    let resolved = pins
        .parts
        .get(part)
        .ok_or_else(|| format!("`{part}` is not a part of the board"))?;
    let band = match (&resolved.generic, resolved.facet.rows.get("r")) {
        (_, Some(text)) => band(text, "ohm")
            .ok_or_else(|| format!("`{part}`: its `r` row `{text}` is not a band"))?,
        (Some(g), None) => generic_resistance(part, g)?,
        (None, None) => {
            let id = &resolved.identity;
            return Err(format!(
                "`{part}` is `{id}`, whose facet has no `r` row; add `r: <value> +/- <tolerance>` to the facet"
            ));
        }
    };
    if band.lo.signum() <= 0 {
        return Err(format!(
            "`{part}`: its resistance band reaches zero or below"
        ));
    }
    Ok(band)
}

/// The band of `r` an unpicked `generic.resistor` states: `r: 100kohm +/- 0.1%` or
/// `r: 99kohm..=101kohm`; a distribution after `~` is no part of the interval. A value with no
/// tolerance has no band: nothing is left nominal (cuprite 7.12).
pub(crate) fn generic_resistance(part: &str, g: &Generic) -> Result<Band, String> {
    let Some(text) = g.field("r") else {
        return Err(format!(
            "generic part `{part}` states no `r`; write `r: <value> +/- <tolerance>`"
        ));
    };
    let spec = text.split('~').next().unwrap_or(text).trim();
    if !(spec.contains("+/-") || spec.contains("..=")) {
        return Err(format!(
            "generic part `{part}` states `r: {text}` with no tolerance; write `r: {spec} +/- <tolerance>`"
        ));
    }
    band(spec, "ohm").ok_or_else(|| format!("generic part `{part}`: `r: {text}` is not a band"))
}
/// The fixed gain written `gain: <n>`, or the reset of `gain: register(<reg>, reset: <n>)`.
fn reset_gain(stage: &Stage) -> Option<i64> {
    let args = stage.args.as_deref()?;
    let g = args.split_once("gain:")?.1;
    let tail = match g.split_once("reset:") {
        Some((_, t)) => t,
        None => g,
    };
    let end = tail.find(|c: char| !(c.is_whitespace() || c.is_ascii_digit()))?;
    tail[..end].trim().parse().ok()
}

fn counts_unit(unit: &str) -> String {
    format!("[{unit}/count]")
}

fn q(x: &Exact, unit: &str) -> String {
    format!("{}{unit}", x.to_canonical())
}

fn band_value(b: &Band, unit: &str) -> Value {
    map([
        ("hi", leaf(&q(&b.hi, unit))),
        ("lo", leaf(&q(&b.lo, unit))),
        ("nom", leaf(&q(&b.nom, unit))),
    ])
}

/// The inputs of one map entry: the volts-per-count band of the converter and the stage that turns
/// a quantity into volts (`volts = gain * quantity + volts_zero`).
struct Entry {
    /// `scale` and `zero` in the chain's unit.
    scale: Band,
    zero: Band,
    offset: Exact,
    range: Band,
    gain_err: Exact,
}

/// `lo..=hi` of a band as one interval leaf.
fn interval(lo: &Exact, hi: &Exact, unit: &str) -> Value {
    leaf(&format!("{}..={}", q(lo, unit), q(hi, unit)))
}

fn entry_value(e: &Entry, noise_counts: &Exact, unit: &str) -> Option<Value> {
    let per = counts_unit(unit);
    let noise = ex_times(noise_counts, &e.scale.hi)?;
    Some(map([
        ("gain_err", leaf(&e.gain_err.to_canonical())),
        ("lsb", interval(&e.scale.lo, &e.scale.hi, &per)),
        ("noise_floor", leaf(&q(&noise, &format!("[{unit}]")))),
        ("offset", leaf(&q(&e.offset, &format!("[{unit}]")))),
        (
            "range",
            interval(&e.range.lo, &e.range.hi, &format!("[{unit}]")),
        ),
        ("scale", band_value(&e.scale, &per)),
        ("zero", band_value(&e.zero, &format!("[{unit}]"))),
    ]))
}

/// `volts per count` of the converter at the extremes of its reference.
fn lsb_volts(adc: &Adc) -> Option<Band> {
    let n = Exact::from_int(1_i64 << adc.bits);
    Some(Band {
        lo: ex_quot(&adc.vref.lo, &n)?,
        nom: ex_quot(&adc.vref.nom, &n)?,
        hi: ex_quot(&adc.vref.hi, &n)?,
    })
}

fn rel_half(b: &Band) -> Option<Exact> {
    let sum = ex_plus(&b.lo, &b.hi)?;
    if sum.is_zero() {
        None
    } else {
        ex_quot(&ex_minus(&b.hi, &b.lo)?, &sum)
    }
}

/// The map entry of a current chain at gain `g`: shunt `r`, the amplifier's bias at a fraction of
/// the reference the converter shares (a ratiometric converter), input offset and linear margins.
fn current_entry(r: &Band, g: i64, csa: &Csa, adc: &Adc) -> Option<Entry> {
    let n = Exact::from_int(1_i64 << adc.bits);
    let lsb = lsb_volts(adc)?;
    let gain = Band {
        lo: ex_times(&ex_int(g), &ex_minus(&ex_int(1), &csa.gain_tol)?)?,
        nom: ex_int(g),
        hi: ex_times(&ex_int(g), &ex_plus(&ex_int(1), &csa.gain_tol)?)?,
    };
    // amps per count: (volts per count) / (gain * r), the worst ends over every source.
    let denom_lo = ex_times(&gain.lo, &r.lo)?;
    let denom_hi = ex_times(&gain.hi, &r.hi)?;
    let scale = Band {
        lo: ex_quot(&lsb.lo, &denom_hi)?,
        nom: ex_quot(&lsb.nom, &ex_times(&gain.nom, &r.nom)?)?,
        hi: ex_quot(&lsb.hi, &denom_lo)?,
    };
    // The bias sits at `bias * N` counts: zero = -bias * N * scale, the same source as the scale.
    let k = ex_times(&csa.bias, &n)?;
    let zero = Band {
        lo: ex_neg(&ex_times(&k, &scale.hi)?)?,
        nom: ex_neg(&ex_times(&k, &scale.nom)?)?,
        hi: ex_neg(&ex_times(&k, &scale.lo)?)?,
    };
    // offset: the input offset over the smallest gain and shunt.
    let offset = ex_quot(&worst(&csa.v_off)?, &denom_lo)?;
    // range: the output swing between the margins, over the nominal gain and shunt.
    let nom = ex_times(&ex_int(g), &r.nom)?;
    let vref = &adc.vref.nom;
    let lo = ex_quot(&ex_minus(&csa.v_lin.0, &ex_times(&csa.bias, vref)?)?, &nom)?;
    let hi = ex_quot(
        &ex_minus(&ex_minus(vref, &csa.v_lin.1)?, &ex_times(&csa.bias, vref)?)?,
        &nom,
    )?;
    Some(Entry {
        gain_err: rel_half(&scale)?,
        scale,
        zero,
        offset,
        range: Band {
            nom: ex_half(&ex_plus(&lo, &hi)?)?,
            lo,
            hi,
        },
    })
}

/// The map entry of a divider chain: `volts = counts * lsb * (top + bottom) / bottom`.
fn divider_entry(top: &Band, bottom: &Band, adc: &Adc) -> Option<Entry> {
    let lsb = lsb_volts(adc)?;
    let ratio_of = |t: &Exact, b: &Exact| ex_quot(&ex_plus(t, b)?, b);
    let scale = Band {
        lo: ex_times(&lsb.lo, &ratio_of(&top.lo, &bottom.hi)?)?,
        nom: ex_times(&lsb.nom, &ratio_of(&top.nom, &bottom.nom)?)?,
        hi: ex_times(&lsb.hi, &ratio_of(&top.hi, &bottom.lo)?)?,
    };
    let n = Exact::from_int(1_i64 << adc.bits);
    let top_end = ex_times(&scale.nom, &n)?;
    Some(Entry {
        gain_err: rel_half(&scale)?,
        scale,
        zero: Band {
            lo: Exact::zero(),
            nom: Exact::zero(),
            hi: Exact::zero(),
        },
        offset: Exact::zero(),
        range: Band {
            lo: Exact::zero(),
            nom: ex_half(&top_end)?,
            hi: top_end,
        },
    })
}

/// The linear code span of a chain, as an interval of counts: the codes whose output the amplifier
/// keeps between its margins (rounded inward), else every code but the two end ones.
fn rails(csa: Option<&Csa>, adc: &Adc) -> Option<(Exact, Exact)> {
    let n = Exact::from_int(1_i64 << adc.bits);
    let last = ex_minus(&n, &ex_int(1))?;
    let Some(csa) = csa else {
        return Some((ex_int(1), ex_minus(&last, &ex_int(1))?));
    };
    let lo = ex_ceil(&ex_times(&ex_quot(&csa.v_lin.0, &adc.vref.lo)?, &n)?)?;
    let hi = ex_floor(&ex_times(
        &ex_minus(&ex_int(1), &ex_quot(&csa.v_lin.1, &adc.vref.lo)?)?,
        &n,
    )?)?;
    Some((lo, hi))
}

fn ex_floor(x: &Exact) -> Option<Exact> {
    // x = num / den: the integer part by comparing against whole numbers, rationals only.
    let mut k = 0_i64;
    let step = |k: i64| Exact::from_int(k);
    while step(k + 1) <= *x {
        k += 1;
        if k > 1 << 30 {
            return None;
        }
    }
    while step(k) > *x {
        k -= 1;
        if k < -(1 << 30) {
            return None;
        }
    }
    Some(step(k))
}

fn ex_ceil(x: &Exact) -> Option<Exact> {
    let f = ex_floor(x)?;
    if f == *x {
        Some(f)
    } else {
        ex_plus(&f, &ex_int(1))
    }
}

/// The last dotted segment of a stage head (`mcu.adc1.ch` is `ch`).
fn last_name(head: &str) -> &str {
    head.rsplit('.').next().unwrap_or(head)
}

/// The part named by a `divider(top: .., bottom: ..)` argument.
fn divider_arg(stage: &Stage, key: &str) -> Option<String> {
    let args = stage.args.as_deref()?;
    let inner = args.strip_prefix('(')?.strip_suffix(')')?;
    inner.split(',').find_map(|p| {
        let (k, v) = p.split_once(':')?;
        (k.trim() == key).then(|| v.trim().to_owned())
    })
}

/// The transfer fields of one chain: absent (an empty map) wherever a facet row is missing.
pub(crate) fn transfer(chain: &Chain, pins: &Pins) -> BTreeMap<String, Value> {
    build(chain, pins).unwrap_or_default()
}

/// Why a chain has no `map`, in one line naming the stage or part and what to add; `None` when
/// the chain has one.
pub(crate) fn why_empty(chain: &Chain, pins: &Pins) -> Option<String> {
    build(chain, pins).err()
}

/// The unpicked `generic.resistor` parts a chain's divider or shunt reads (a map built from
/// them is read over their stated bands: the chain is `sketch` there, cuprite 7.12).
pub(crate) fn sketch_parts(chain: &Chain, pins: &Pins) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for s in &chain.stages {
        names.push(s.head.clone());
        names.extend(divider_arg(s, "top"));
        names.extend(divider_arg(s, "bottom"));
    }
    let mut out: Vec<String> = Vec::new();
    for n in names {
        let generic = pins.parts.get(&n).is_some_and(|p| p.generic.is_some());
        if generic && !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// The fields of the chain's transfer, or the reason there are none.
fn build(chain: &Chain, pins: &Pins) -> Result<BTreeMap<String, Value>, String> {
    let adc_stage = chain
        .stages
        .iter()
        .find(|s| last_name(&s.head) == "ch")
        .ok_or("it has no `<mcu>.<adc>.ch(<n>)` stage")?;
    let mcu = adc_stage.head.split('.').next().unwrap_or_default();
    let adc = pins
        .parts
        .get(mcu)
        .ok_or_else(|| format!("stage `{}`: `{mcu}` is not a part", adc_stage.name))
        .and_then(|p| {
            adc_row(&p.facet)
                .map_err(|e| format!("stage `{}`: facet of `{mcu}`: {e}", adc_stage.name))
        })?;
    let unit = match chain.quantity.as_str() {
        "Current" => "A",
        "Voltage" => "V",
        other => {
            return Err(format!(
                "a `{other}` chain has no map in v0: the thermistor (`ntc`) and op-amp (`amp`) stage forms are v0.5 (cuprite 7.5, 7.21)"
            ));
        }
    };
    let mut entries: Vec<(String, Entry)> = Vec::new();
    let amp = chain.stages.iter().find(|s| last_name(&s.head) == "csa");
    let divider = chain.stages.iter().find(|s| s.head == "divider");
    let mut csa = None;
    let mut gain_reset = None;
    if unit == "A" {
        let amp = amp.ok_or("a Current chain needs a `<part>.csa(ch: .., gain: ..)` stage")?;
        let part = amp.head.split('.').next().unwrap_or_default();
        let parsed = pins
            .parts
            .get(part)
            .ok_or_else(|| format!("stage `{}`: `{part}` is not a part", amp.name))
            .and_then(|p| {
                csa_row(&p.facet)
                    .map_err(|e| format!("stage `{}`: facet of `{part}`: {e}", amp.name))
            })?;
        let shunt = shunt_of(chain, pins)?;
        gain_reset = reset_gain(amp);
        for g in &parsed.gains {
            let e = current_entry(&shunt, *g, &parsed, &adc)
                .ok_or("the interval arithmetic of the shunt and gain overflows")?;
            entries.push((g.to_string(), e));
        }
        csa = Some(parsed);
    } else {
        if let Some(a) = amp {
            return Err(format!(
                "stage `{}`: a Voltage chain with an amplifier stage has no map in v0",
                a.name
            ));
        }
        let d = divider.ok_or(
            "it has no `divider(top: <part>, bottom: <part>)` stage; a chain straight into the converter has no map in v0",
        )?;
        let end = |key: &str| {
            let part = divider_arg(d, key).ok_or_else(|| {
                format!(
                    "stage `{}`: `divider` has no `{key}: <part>` argument",
                    d.name
                )
            })?;
            resistance(pins, &part).map_err(|e| format!("stage `{}`, {key}: {e}", d.name))
        };
        let (top, bottom) = (end("top")?, end("bottom")?);
        let e = divider_entry(&top, &bottom, &adc)
            .ok_or("the interval arithmetic of the divider overflows")?;
        entries.push(("fixed".to_owned(), e));
    }
    let table: BTreeMap<String, Value> = entries
        .iter()
        .filter_map(|(k, e)| Some((k.clone(), entry_value(e, &adc.noise_counts, unit)?)))
        .collect();
    let mut out = BTreeMap::new();
    out.insert("map".to_owned(), Value::Map(table));
    out.insert("bits".to_owned(), leaf(&adc.bits.to_string()));
    out.insert("unit".to_owned(), leaf(unit));
    if let Some((lo, hi)) = rails(csa.as_ref(), &adc) {
        out.insert(
            "rails".to_owned(),
            leaf(&format!("{}..={}", lo.to_canonical(), hi.to_canonical())),
        );
    }
    if let Some(g) = gain_reset {
        out.insert("gain_reset".to_owned(), leaf(&g.to_string()));
    }
    Ok(out)
}

/// The shunt of a Current chain: the first stage that is a resistor part with a band; else the
/// reason the first resistor-like stage has none.
fn shunt_of(chain: &Chain, pins: &Pins) -> Result<Band, String> {
    let mut first_err = None;
    for s in &chain.stages {
        let Some(p) = pins.parts.get(&s.head) else {
            continue;
        };
        if p.facet.class != "resistor" {
            continue;
        }
        match resistance(pins, &s.head) {
            Ok(b) => return Ok(b),
            Err(e) => {
                first_err.get_or_insert(format!("stage `{}`, shunt: {e}", s.name));
            }
        }
    }
    Err(first_err.unwrap_or_else(|| {
        "it has no shunt stage: a resistor part ahead of the `csa` stage".to_owned()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex(n: i64, d: i64) -> Exact {
        Exact::ratio(n, d).expect("ratio")
    }

    #[test]
    fn a_quantity_reads_its_prefix() {
        assert_eq!(quantity("1mohm", "ohm"), Some(ex(1, 1000)));
        assert_eq!(quantity("100kohm", "ohm"), Some(ex_int(100_000)));
        assert_eq!(quantity("-4mV", "V"), Some(ex(-4, 1000)));
        assert_eq!(quantity("1mohm", "V"), None);
    }

    #[test]
    fn a_percent_band_is_nominal_plus_and_minus_its_share() {
        let b = band("3.3V +/- 1%", "V").expect("band");
        assert_eq!(
            (b.lo, b.nom, b.hi),
            (ex(3267, 1000), ex(33, 10), ex(3333, 1000))
        );
    }

    #[test]
    fn a_range_band_has_its_midpoint_as_nominal() {
        let c = band("-4mV..=4mV", "V").expect("band");
        assert_eq!((c.lo, c.nom, c.hi), (ex(-4, 1000), ex_int(0), ex(4, 1000)));
    }

    #[test]
    fn an_absolute_band_reads_and_a_word_is_no_band() {
        assert!(band("3.3V +/- 0.1V", "V").is_some());
        assert!(band("fast", "V").is_none());
    }

    #[test]
    fn floor_and_ceil_round_rationals() {
        assert_eq!(ex_floor(&ex(7, 2)), Some(ex_int(3)));
        assert_eq!(ex_ceil(&ex(7, 2)), Some(ex_int(4)));
        assert_eq!(ex_floor(&ex(-7, 2)), Some(ex_int(-4)));
        assert_eq!(ex_ceil(&ex_int(5)), Some(ex_int(5)));
    }

    #[test]
    fn a_record_text_splits_outside_brackets() {
        let rows = fields("{ a: [1, 2], b: { c: 3 }, d: 4 }");
        let keys: Vec<&str> = rows.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["a", "b", "d"]);
    }
}
