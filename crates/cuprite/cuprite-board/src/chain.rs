//! `SenseChain@1`, structural layer (cuprite 7.5, decision D8): what a sense chain says about
//! the board without any H row run. `cup` names the rows it did not run in `unchecked`.

use std::collections::BTreeMap;

use cuprite_front::{Board, Chain, Facet, Failure, Stage};
use regolith_carry::Value;

use crate::netlist::{Pins, leaf, map, pin_nets, unresolved};

/// The chain rows of 7.5 that read a chain: H1 (CSA settling, only with a CSA stage), H2, H3
/// and H4. None is run by this reader.
fn unchecked(chain: &Chain) -> Vec<String> {
    let csa = chain
        .stages
        .iter()
        .any(|s| s.head.rsplit('.').next() == Some("csa"));
    let rows: &[&str] = if csa {
        &["h1", "h2", "h3", "h4"]
    } else {
        &["h3", "h4"]
    };
    rows.iter().map(|r| (*r).to_owned()).collect()
}

/// `key: value` arguments of a stage call, split at the commas outside brackets.
fn named(args: Option<&str>) -> Vec<(String, String)> {
    let inner = args
        .and_then(|a| a.strip_prefix('('))
        .and_then(|a| a.strip_suffix(')'))
        .unwrap_or("");
    let (mut out, mut depth, mut start) = (Vec::new(), 0_u32, 0);
    for (i, ch) in inner.char_indices().chain([(inner.len(), ',')]) {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                let piece = &inner[start..i];
                start = i + 1;
                let (k, v) = piece.split_once(':').unwrap_or(("", piece));
                if !piece.trim().is_empty() {
                    out.push((k.trim().to_owned(), v.trim().to_owned()));
                }
            }
            _ => {}
        }
    }
    out
}

fn list(items: &[String]) -> Value {
    Value::List(items.iter().map(|x| leaf(x)).collect())
}

/// The pins of `part` the stage touches: the CSA channel's roles for `<part>.csa(ch: ..)`,
/// else every pin of the part that a net holds.
fn pins_of(
    part: &str,
    function: Option<&str>,
    args: &[(String, String)],
    facet: &Facet,
    on_net: &BTreeMap<(String, String), String>,
) -> Vec<String> {
    let channel = args
        .iter()
        .find(|(k, _)| k == "ch")
        .and_then(|(_, v)| v.chars().next())
        .filter(char::is_ascii_lowercase)
        .map(|c| usize::from(c as u8 - b'a'));
    let mut out: Vec<String> = match (function, channel) {
        (Some("csa"), Some(i)) => ["csa_in_p", "csa_in_n", "csa_out"]
            .iter()
            .filter_map(|role| facet.pin_role_lists.get(*role)?.get(i))
            .map(|pin| format!("{part}.{pin}"))
            .collect(),
        _ => facet
            .pins
            .iter()
            .filter(|p| on_net.contains_key(&(part.to_owned(), (*p).clone())))
            .map(|p| format!("{part}.{p}"))
            .collect(),
    };
    out.sort();
    out
}

/// The part a stage head starts with, by its name on the flat board, and the rest of the head:
/// the longest dotted prefix that names a part (`l1.drv` of `l1.drv.csa`, flat `l1__drv`), else
/// the first word.
fn split_head(head: &str, pins: &Pins) -> (String, Option<String>) {
    let mut cuts = head.match_indices('.').map(|(i, _)| i);
    let hit = cuts.rfind(|&i| pins.parts.contains_key(&head[..i].replace('.', "__")));
    match hit.or_else(|| head.find('.')) {
        Some(i) => (head[..i].replace('.', "__"), Some(head[i + 1..].to_owned())),
        None => (head.to_owned(), None),
    }
}

/// A stage that is a part, a function of a part (`drv.csa(..)`) or a function over parts
/// (`divider(top: r_vt, bottom: r_vb)`).
fn stage_row(
    stage: &Stage,
    pins: &Pins,
    on_net: &BTreeMap<(String, String), String>,
) -> Result<Value, Failure> {
    let args = named(stage.args.as_deref());
    let (first, rest) = split_head(&stage.head, pins);
    let (first, rest) = (first.as_str(), rest.as_deref());
    let mut parts: Vec<String> = Vec::new();
    let mut found: Vec<String> = Vec::new();
    let function = if pins.parts.contains_key(first) {
        let facet = pins.facet(first, &stage.at)?;
        found = pins_of(first, rest, &args, &facet, on_net);
        parts.push(first.to_owned());
        rest
    } else {
        for (_, v) in &args {
            if let Some(p) = pins.parts.get(v) {
                parts.push(v.clone());
                found.extend(pins_of(v, None, &[], &p.facet, on_net));
            }
        }
        let inst = format!("{first}__");
        if pins.parts.keys().any(|p| p.starts_with(&inst)) {
            // `<inst>.<part>`: a path into an instance to no part
            return Err(unresolved(&stage.head, &stage.at));
        }
        (stage.head != "none").then_some(stage.head.as_str())
    };
    found.sort();
    let mut row = vec![("parts", list(&parts)), ("pins", list(&found))];
    if let Some(f) = function {
        row.push(("function", leaf(f)));
    }
    Ok(Value::Map(
        row.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
    ))
}

/// `adc: { block, channel, net, pin }` of the chain's `<mcu>.<block>.ch(<n>)` stage: the MCU pin
/// the board gives the channel (`as <block>.in<n>`) and its net.
fn adc_row(stage: &Stage, board: &Board) -> Result<Option<(Value, String)>, Failure> {
    let segments: Vec<&str> = stage.head.split('.').collect();
    let [mcu, block, "ch"] = segments[..] else {
        return Ok(None);
    };
    let channel = stage
        .args
        .as_deref()
        .and_then(|a| a.strip_prefix('('))
        .and_then(|a| a.strip_suffix(')'))
        .map_or("", str::trim);
    let role = format!("{block}.in{channel}");
    let hit = board.nets.iter().find_map(|n| {
        let m = n
            .members
            .iter()
            .find(|m| m.part == mcu && m.function.as_deref() == Some(role.as_str()))?;
        Some((n.name.clone(), format!("{mcu}.{}", m.pin)))
    });
    let Some((net, pin)) = hit else {
        return Err(unresolved(&role, &stage.at));
    };
    let row = map([
        ("block", leaf(block)),
        ("channel", leaf(channel)),
        ("net", leaf(&net)),
        ("pin", leaf(&pin)),
    ]);
    Ok(Some((row, pin)))
}

/// `sense_chain.<name>` of every chain of the board, as a map from the chain name.
pub(crate) fn sense_chains(board: &Board, pins: &Pins) -> Result<BTreeMap<String, Value>, Failure> {
    let on_net = pin_nets(board, pins);
    let mut out = BTreeMap::new();
    for chain in &board.chains {
        let mut stages = BTreeMap::new();
        let mut row = BTreeMap::new();
        for stage in &chain.stages {
            let value = match adc_row(stage, board)? {
                Some((adc, pin)) => {
                    row.insert("adc".to_owned(), adc);
                    let part = pin.split('.').next().unwrap_or_default().to_owned();
                    map([
                        (
                            "function",
                            leaf(stage.head.split_once('.').map_or("", |h| h.1)),
                        ),
                        ("parts", list(&[part])),
                        ("pins", list(&[pin])),
                    ])
                }
                None => stage_row(stage, pins, &on_net)?,
            };
            stages.insert(stage.name.clone(), value);
        }
        row.extend(crate::transfer::transfer(chain, pins));
        row.insert("quantity".to_owned(), leaf(&chain.quantity));
        row.insert("stages".to_owned(), Value::Map(stages));
        row.insert("in_modes".to_owned(), list(&chain.in_modes));
        if let Some(p) = &chain.plant {
            row.insert("plant".to_owned(), leaf(p));
        }
        row.insert("unchecked".to_owned(), list(&unchecked(chain)));
        if out.insert(chain.name.clone(), Value::Map(row)).is_some() {
            let what = format!("`sense_chain {}` declared twice", chain.name);
            return Err(Failure::not_built(what, &chain.at));
        }
    }
    Ok(out)
}

/// One note per chain whose transfer map is empty (its cause and what to add) and per chain whose
/// map is read over the stated bands of unpicked generic parts (`sketch`, cuprite 7.12).
pub(crate) fn chain_notes(board: &Board, pins: &Pins) -> Vec<String> {
    let mut out = Vec::new();
    for chain in &board.chains {
        if let Some(why) = crate::transfer::why_empty(chain, pins) {
            out.push(format!(
                "sense_chain.{}: no transfer map: {why}; a reader of this chain is not built",
                chain.name
            ));
            continue;
        }
        let sketch = crate::transfer::sketch_parts(chain, pins);
        if !sketch.is_empty() {
            out.push(format!(
                "sense_chain.{}: map read over the stated bands of unpicked generic parts {} (sketch)",
                chain.name,
                sketch.join(", ")
            ));
        }
    }
    out
}
