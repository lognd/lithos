//! The transfer fields of a `sense_chain` of the board carry (cuprite 7.5, decisions N14-C155 and
//! D14): the nominal map `q = zero + scale * counts` of a reading, its error terms, the counts
//! bounds that mean "clipped", and the converter's resolution. Every field is optional: an absent
//! facet row leaves the field absent in the carry, and the lookup names what is missing (D14, "an
//! absent field").

use std::collections::BTreeMap;

use regolith_carry::Value;
use regolith_diag::Symbol;
use regolith_num::Exact;

use super::{SenseChain, map, word};
use crate::types::FrontFailure;

/// A band with its stated nominal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainBand {
    /// The lower end.
    pub lo: Exact,
    /// The nominal.
    pub nom: Exact,
    /// The upper end.
    pub hi: Exact,
}

/// The transfer of one gain of a chain (the key `fixed` where the chain has no programmable gain).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChainMap {
    /// The map key, `20` or `fixed`.
    pub gain: Symbol,
    /// Quantity per count.
    pub scale: Option<ChainBand>,
    /// The quantity at zero counts.
    pub zero: Option<ChainBand>,
    /// The least and greatest quantity per count (one count's span).
    pub lsb: Option<(Exact, Exact)>,
    /// The worst-case input offset as a quantity.
    pub offset: Option<Exact>,
    /// The relative half width of `scale`.
    pub gain_err: Option<Exact>,
    /// The noise floor as a quantity.
    pub noise_floor: Option<Exact>,
    /// The quantity range the chain covers without clipping.
    pub range: Option<(Exact, Exact)>,
}

/// The transfer fields of one chain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChainTransfer {
    /// The converter's resolution in bits.
    pub bits: Option<u8>,
    /// The unit of the reading, `A` or `V`.
    pub unit: Option<Symbol>,
    /// The counts at and between which the reading is not clipped.
    pub rails: Option<(u64, u64)>,
    /// The programmable-gain amplifier's reset gain.
    pub gain_reset: Option<u32>,
    /// One entry per gain key, in key order.
    pub maps: Vec<ChainMap>,
}

impl SenseChain {
    /// The map of `gain` (`None`: the reset gain, or the one `fixed` entry). The error names the
    /// absent carry field, `sense_chain.<chain>.<field>` (D14).
    ///
    /// # Errors
    /// The name of the field the carry does not hold.
    pub fn map_for(&self, gain: Option<u32>) -> Result<&ChainMap, String> {
        let at = |f: &str| format!("sense_chain.{}.{f}", self.name);
        let t = &self.transfer;
        if t.maps.is_empty() {
            return Err(at("map"));
        }
        if let Some(m) = t.maps.iter().find(|m| m.gain.as_str() == "fixed") {
            return Ok(m);
        }
        let key = gain.or(t.gain_reset).ok_or_else(|| at("gain_reset"))?;
        t.maps
            .iter()
            .find(|m| m.gain.as_str() == key.to_string())
            .ok_or_else(|| at(&format!("map.{key}")))
    }
}

fn unsupported(what: String) -> FrontFailure {
    super::unsupported(what)
}

/// An exact number with an optional `[unit]` suffix: `-547250/6767[A]`, `0.0402[A/count]`.
fn exact(text: &str, what: &str) -> Result<Exact, FrontFailure> {
    let num = text.split('[').next().unwrap_or("").trim();
    let bad = || unsupported(format!("board_netlist field {what}: number `{text}`"));
    let one = |s: &str| Exact::from_decimal(s).map_err(|_| bad());
    match num.split_once('/') {
        Some((n, d)) => one(n)?.checked_div(&one(d)?).map_err(|_| bad()),
        None => one(num),
    }
}

/// `lo..=hi`, each end an [`exact`].
fn span(text: &str, what: &str) -> Result<(Exact, Exact), FrontFailure> {
    let (lo, hi) = text
        .split_once("..=")
        .ok_or_else(|| unsupported(format!("board_netlist field {what}: interval `{text}`")))?;
    Ok((exact(lo, what)?, exact(hi, what)?))
}

fn leaf<'a>(
    m: &'a BTreeMap<String, Value>,
    key: &str,
    what: &str,
) -> Result<Option<&'a str>, FrontFailure> {
    m.get(key)
        .map(|v| word(v, &format!("{what}.{key}")))
        .transpose()
}

fn band(
    m: &BTreeMap<String, Value>,
    key: &str,
    what: &str,
) -> Result<Option<ChainBand>, FrontFailure> {
    let Some(v) = m.get(key) else {
        return Ok(None);
    };
    let b = map(v, what)?;
    let at = format!("{what}.{key}");
    let part = |k: &str| -> Result<Exact, FrontFailure> {
        let v = b
            .get(k)
            .ok_or_else(|| unsupported(format!("board_netlist field {at}.{k} absent")))?;
        exact(word(v, &at)?, &at)
    };
    Ok(Some(ChainBand {
        lo: part("lo")?,
        nom: part("nom")?,
        hi: part("hi")?,
    }))
}

fn entry(gain: &str, m: &BTreeMap<String, Value>, chain: &str) -> Result<ChainMap, FrontFailure> {
    let what = format!("sense_chain.{chain}.map.{gain}");
    let num = |k: &str| -> Result<Option<Exact>, FrontFailure> {
        leaf(m, k, &what)?
            .map(|t| exact(t, &format!("{what}.{k}")))
            .transpose()
    };
    let pair = |k: &str| -> Result<Option<(Exact, Exact)>, FrontFailure> {
        leaf(m, k, &what)?
            .map(|t| span(t, &format!("{what}.{k}")))
            .transpose()
    };
    Ok(ChainMap {
        gain: Symbol::new(gain),
        scale: band(m, "scale", &what)?,
        zero: band(m, "zero", &what)?,
        lsb: pair("lsb")?,
        offset: num("offset")?,
        gain_err: num("gain_err")?,
        noise_floor: num("noise_floor")?,
        range: pair("range")?,
    })
}

/// `v` in the narrower integer type of the field `k`.
fn narrow<T: TryFrom<u64>>(v: u64, what: &str, k: &str) -> Result<T, FrontFailure> {
    v.try_into()
        .map_err(|_| unsupported(format!("board_netlist field {what}.{k}: `{v}`")))
}

/// The transfer fields of the chain `name`, read from its carry record `c`.
pub(super) fn read(name: &str, c: &BTreeMap<String, Value>) -> Result<ChainTransfer, FrontFailure> {
    let what = format!("sense_chain.{name}");
    let int = |k: &str| -> Result<Option<u64>, FrontFailure> {
        leaf(c, k, &what)?
            .map(|t| {
                t.parse()
                    .map_err(|_| unsupported(format!("board_netlist field {what}.{k}: `{t}`")))
            })
            .transpose()
    };
    let rails = match leaf(c, "rails", &what)? {
        Some(t) => {
            let bad = || unsupported(format!("board_netlist field {what}.rails: `{t}`"));
            let (lo, hi) = t.split_once("..=").ok_or_else(bad)?;
            Some((
                lo.parse().map_err(|_| bad())?,
                hi.parse().map_err(|_| bad())?,
            ))
        }
        None => None,
    };
    let mut maps = Vec::new();
    if let Some(v) = c.get("map") {
        for (gain, e) in map(v, &format!("{what}.map"))? {
            maps.push(entry(gain, map(e, &format!("{what}.map"))?, name)?);
        }
    }
    Ok(ChainTransfer {
        bits: int("bits")?.map(|v| narrow(v, &what, "bits")).transpose()?,
        unit: leaf(c, "unit", &what)?.map(Symbol::new),
        rails,
        gain_reset: int("gain_reset")?
            .map(|v| narrow(v, &what, "gain_reset"))
            .transpose()?,
        maps,
    })
}
