//! The `Sensor<..>` parameters of a task, bound to the sense chain and the result register of the
//! `run` line's argument (quartzite 12.1; decisions D12, N14-Q290, N14-C155, N14-Q292).

use quartzite_front::{
    AdcMode, Board, ChainBand, ChainMap, FactDb, Items, LetValue, ParamTy, PeripheralFact,
    RegisterFact, Run, RunArg, SenseChain, SenseTake, Task,
};
use quartzite_lir::Symbol;
use regolith_num::Exact;

use crate::adc::{result_place, takes};
use crate::body::{Affine, CountBind, SensorBind};
use crate::rt::{internal, unsupported};
use crate::types::MidFailure;

/// The parameters of `task` whose type `keep` accepts, each with its index and the handle the
/// `run` line binds it to.
///
/// # Errors
/// An internal defect when a kept parameter is bound to something that is no handle.
pub(crate) fn handle_params<'a>(
    task: &'a Task,
    run: &'a Run,
    keep: fn(&ParamTy) -> bool,
) -> Result<Vec<(usize, &'a quartzite_front::Param, &'a regolith_diag::Symbol)>, MidFailure> {
    let mut out = Vec::new();
    for (i, (p, a)) in task.params.iter().zip(&run.args).enumerate() {
        if !keep(&p.ty) {
            continue;
        }
        let RunArg::Handle(h) = a else {
            return Err(internal(format!(
                "parameter `{}` not bound to a handle",
                p.name
            )));
        };
        out.push((i, p, h));
    }
    Ok(out)
}

fn num(r: Result<Exact, regolith_num::NumError>) -> Result<Exact, MidFailure> {
    r.map_err(|e| unsupported(format!("a sense chain term out of exact range: {e}")))
}

/// Half the width of a band, `(hi - lo) / 2`.
fn half_width(b: &ChainBand) -> Result<Exact, MidFailure> {
    let w = num(b.hi.checked_sub(&b.lo))?;
    num(w.checked_div(&Exact::from_int(2)))
}

/// `value(c) = zero.nom + scale.nom * c` and `bound(c) = hw(zero) + hw(scale) * c + offset +
/// noise_floor + lsb.hi / 2` (N14-C155, N14-Q292); `gain_err` is not added again, since `hw(scale)`
/// holds it.
fn lines(chain: &SenseChain, m: &ChainMap) -> Result<(Affine, Affine), MidFailure> {
    let absent = |f: &str| {
        unsupported(format!(
            "the carry holds no `sense_chain.{}.{f}`, which the reading's bound needs; not built",
            chain.name
        ))
    };
    let zero = m.zero.as_ref().ok_or_else(|| absent("map.zero"))?;
    let scale = m.scale.as_ref().ok_or_else(|| absent("map.scale"))?;
    let offset = m.offset.as_ref().ok_or_else(|| absent("map.offset"))?;
    let noise = m
        .noise_floor
        .as_ref()
        .ok_or_else(|| absent("map.noise_floor"))?;
    let (_, lsb) = m.lsb.as_ref().ok_or_else(|| absent("map.lsb"))?;
    let half_lsb = num(lsb.checked_div(&Exact::from_int(2)))?;
    let a = num(half_width(zero)?.checked_add(offset))?;
    let a = num(a.checked_add(noise))?;
    let a = num(a.checked_add(&half_lsb))?;
    Ok((
        Affine {
            a: zero.nom.clone(),
            b: scale.nom.clone(),
        },
        Affine {
            a,
            b: half_width(scale)?,
        },
    ))
}

/// The chain a `Sensor` handle reads, or `None` for a handle that is not a channel read.
fn sense_of<'i>(items: &'i Items, handle: &Symbol) -> Option<&'i SenseTake> {
    items.lets.iter().find_map(|l| match &l.value {
        LetValue::Sense(s) if l.name == *handle => Some(s),
        _ => None,
    })
}

/// One [`SensorBind`] per `Sensor<..>` parameter of `task` that reads a sense chain, in parameter
/// order.
///
/// # Errors
/// `MidDefect::Unsupported` naming what is not built: a transfer field the carry lacks
/// (`sense_chain.<chain>.<field>`), a triggered channel read by a task its converter does not
/// release, a converter whose results the facts do not state.
pub(crate) fn sensor_binds(
    items: &Items,
    task: &Task,
    run: &Run,
    board: &Board,
    facts: &FactDb,
) -> Result<Vec<SensorBind>, MidFailure> {
    let mut out = Vec::new();
    for (i, p, h) in handle_params(task, run, |t| matches!(t, ParamTy::Sensor(_)))? {
        let Some(sense) = sense_of(items, h) else {
            continue;
        };
        out.push(one(items, (i, &p.name), sense, run, board, facts)?);
    }
    Ok(out)
}

/// One [`CountBind`] per `Sensor<..>` parameter of `task` that reads an encoder count, in
/// parameter order: the timer's `CNT` register, whose field must start at bit 0.
///
/// # Errors
/// `MidDefect::Unsupported` naming the fact the facts lack (no `CNT` register, a field not at bit 0).
pub(crate) fn count_binds(
    items: &Items,
    task: &Task,
    run: &Run,
    facts: &FactDb,
) -> Result<Vec<CountBind>, MidFailure> {
    let mut out = Vec::new();
    for (i, _, h) in handle_params(task, run, |t| matches!(t, ParamTy::Sensor(_)))? {
        let Some(take) = items.lets.iter().find_map(|l| match &l.value {
            LetValue::Count(c) if l.name == *h => Some(c),
            _ => None,
        }) else {
            continue;
        };
        let per = facts
            .peripheral(&take.timer)
            .ok_or_else(|| internal(format!("no peripheral `{}`", take.timer)))?;
        let cnt = Symbol::new("CNT");
        let r = facts.register(&per.block, &cnt).ok_or_else(|| {
            unsupported(format!(
                "the facts of `{}` state no `CNT` register, which the encoder count of `{}` reads",
                per.block, take.timer
            ))
        })?;
        let (shift, width) = counts_in(r, Some(&cnt)).ok_or_else(|| {
            unsupported(format!(
                "the `CNT` register of `{}` has no `CNT` field",
                per.block
            ))
        })?;
        if shift != 0 {
            return Err(unsupported(format!(
                "the `CNT` field of `{}` starts at bit {shift}, not 0",
                per.block
            )));
        }
        out.push(CountBind {
            param: u32::try_from(i).map_err(|_| internal("a parameter index above u32"))?,
            timer: take.timer.clone(),
            space: per.space.clone(),
            addr: per.base + r.offset,
            reg_bits: r.bits,
            width,
            per_rev: take.per_rev,
        });
    }
    Ok(out)
}

fn one(
    items: &Items,
    (param, name): (usize, &Symbol),
    sense: &SenseTake,
    run: &Run,
    board: &Board,
    facts: &FactDb,
) -> Result<SensorBind, MidFailure> {
    let chain = board
        .sense_chains()
        .iter()
        .find(|c| c.name == sense.chain)
        .ok_or_else(|| internal(format!("no sense chain `{}` after stage 3", sense.chain)))?;
    let m = chain.map_for(None).map_err(|f| {
        unsupported(format!(
            "parameter `{name}`: the carry holds no `{f}`; the reading is not built"
        ))
    })?;
    let (value, bound) = lines(chain, m)?;
    let t = &chain.transfer;
    let counts = t.bits.ok_or_else(|| {
        unsupported(format!(
            "the carry holds no `sense_chain.{}.bits`; not built",
            chain.name
        ))
    })?;
    let unit = t.unit.clone().ok_or_else(|| {
        unsupported(format!(
            "the carry holds no `sense_chain.{}.unit`; not built",
            chain.name
        ))
    })?;
    let take = takes(items)
        .find(|t| t.converter == sense.converter)
        .ok_or_else(|| internal(format!("no take of `{}`", sense.converter)))?;
    if matches!(take.mode, AdcMode::Triggered { .. }) && run.event.is_none() {
        return Err(unsupported(format!(
            "task `{}` reads `{}.ch({})` of a triggered take but is not released by its end of \
             sequence (Q31105 routed_channel_read_without_stream)",
            run.task, sense.converter, sense.channel
        )));
    }
    let (reg, field) = result_place(items, facts, sense).ok_or_else(|| {
        unsupported(format!(
            "the facts of `{}` state no results register for channel {}",
            sense.converter, sense.channel
        ))
    })?;
    let (per, r, shift, width) = counts_field(facts, sense, &reg, field.as_ref())?;
    Ok(SensorBind {
        param: u32::try_from(param).map_err(|_| internal("a parameter index above u32"))?,
        chain: chain.name.clone(),
        unit,
        space: per.space.clone(),
        addr: per.base + r.offset,
        reg_bits: r.bits,
        shift,
        width,
        counts,
        value,
        bound,
    })
}

/// The converter's peripheral, its results register and the counts field of it: `(shift, width)`.
fn counts_field<'f>(
    facts: &'f FactDb,
    sense: &SenseTake,
    reg: &Symbol,
    field: Option<&Symbol>,
) -> Result<(&'f PeripheralFact, &'f RegisterFact, u8, u8), MidFailure> {
    let per = facts
        .peripheral(&sense.converter)
        .ok_or_else(|| internal(format!("no peripheral `{}`", sense.converter)))?;
    let r = facts
        .register(&per.block, reg)
        .ok_or_else(|| internal(format!("no register `{reg}` of `{}`", per.block)))?;
    let (shift, width) = counts_in(r, field)
        .ok_or_else(|| unsupported(format!("result register `{reg}` has no one counts field")))?;
    Ok((per, r, shift, width))
}

/// The `(shift, width)` of the counts in a register: the named field, the sole field, or all of it.
fn counts_in(r: &RegisterFact, field: Option<&Symbol>) -> Option<(u8, u8)> {
    let named = field.map(|f| r.fields.iter().find(|x| &x.name == f));
    match (named, r.fields.as_slice()) {
        (Some(x), _) => x.map(|x| (x.lo, x.bits)),
        (None, [only]) => Some((only.lo, only.bits)),
        (None, []) => Some((0, r.bits)),
        (None, _) => None,
    }
}
