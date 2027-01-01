//! The ADC claim of a top-level `let` (quartzite 5.1a rule 8): the trigger route and the
//! sample time, each read from the facts of the converter and of the part.

use regolith_diag::Symbol;
use regolith_num::Exact;

use super::pwm::{kernel_clock, named, timer_handle, twice, unsup};
use super::tree::{Arg, V, Val};
use super::{Kind, R, Rd, Stop};
use crate::types::{AdcMode, AdcTake, Let, LetValue, PeripheralFact};

// frob:accept DUP002 because="adc, count and pwm takes each read one resource kind; the shared lines are the take lookup, the checks differ; drop when frob ~ZQQAAW6 ships"
/// The `let` value of `board.<adc>.claim(..)`; `None` when `v` is no converter claim.
pub(super) fn read(
    rd: &mut Rd<'_>,
    v: &Val,
    lets: &[Let],
    failed: &[String],
) -> R<Option<LetValue>> {
    let V::Call(segs, args) = &v.v else {
        return Ok(None);
    };
    if segs.len() != 3 || segs[2] != "claim" {
        return Ok(None);
    }
    let rest = rd.board_path(segs, v.span)?;
    let name = Symbol::new(rest[0].clone());
    let Some(p) = rd.facts.peripheral(&name).cloned() else {
        return Ok(None);
    };
    if rd.facts.sample(&p.block).is_none() {
        return Ok(None);
    }
    if let Some(first) = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::AdcTake(t) if t.converter == name))
    {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(twice(rd, v.span, format!("`{alias}.{name}`"), &first.span));
    }
    // `continuous` is the one positional argument: a free-running converter has no trigger.
    let (continuous, args): (Vec<&Arg>, Vec<&Arg>) = args
        .iter()
        .partition(|a| a.name.is_none() && matches!(&a.val.v, V::Word(w) if w == "continuous"));
    let args: Vec<Arg> = args.into_iter().cloned().collect();
    let (mode, sample) = if continuous.is_empty() {
        if let Some(offset) = args.iter().find(|a| a.name.as_deref() == Some("offset")) {
            return Err(unsup(
                offset.name_span.unwrap_or(v.span),
                "offset",
                "a sample starts at its trigger, so a claim has no `offset:`",
            ));
        }
        let [trigger, sample] = named(&args, &["trigger", "min_sample_time"], v.span)?[..] else {
            return Err(unsup(v.span, "claim", "a claim reads two named arguments"));
        };
        let (Some(trigger), Some(sample)) = (trigger, sample) else {
            return Err(unsup(
                v.span,
                "claim",
                "an ADC claim states `trigger:` and `min_sample_time:`, or `continuous` and `min_sample_time:`",
            ));
        };
        let (timer, event, select) = route(rd, &p, &trigger.val, lets, failed)?;
        let mode = AdcMode::Triggered {
            trigger: (timer, event),
            offset_s: Exact::from_int(0),
            select,
        };
        (mode, sample)
    } else {
        let [Some(sample)] = named(&args, &["min_sample_time"], v.span)?[..] else {
            return Err(unsup(
                v.span,
                "claim",
                "a continuous ADC claim states `min_sample_time:` and nothing else",
            ));
        };
        (AdcMode::Continuous, sample)
    };
    let sample_s = rd.qty(&sample.val, Kind::Time)?;
    let (code, t_conv_s) = sample_time(rd, &p, &sample.val, &sample_s)?;
    Ok(Some(LetValue::AdcTake(AdcTake {
        converter: name,
        mode,
        sample_code: code,
        sample_s,
        t_conv_s,
    })))
}

/// The timer, the event and the selector codes of a trigger route.
type Trigger = (Symbol, Symbol, Vec<(Symbol, u64)>);

/// `trigger: <timer handle>.<event>`: the timer, the event and the selector codes of its route.
fn route(
    rd: &mut Rd<'_>,
    p: &PeripheralFact,
    v: &Val,
    lets: &[Let],
    failed: &[String],
) -> R<Trigger> {
    let V::Path(segs) = &v.v else {
        return Err(rd
            .unsupported_val_as(v, "a timer handle and an event, `tim1.update`")
            .into());
    };
    let [handle, event] = &segs[..] else {
        return Err(rd
            .unsupported_val_as(v, "a timer handle and an event, `tim1.update`")
            .into());
    };
    let take = timer_handle(rd, handle, v.span, lets, failed)?;
    let event = Symbol::new(event.clone());
    let block = rd
        .facts
        .peripheral(&take.timer)
        .map(|t| t.block.clone())
        .unwrap_or_default();
    if rd.facts.generator(&block, &event).is_none() {
        return Err(rd.user(
            "Q03306",
            v.span,
            &[
                ("s", format!("{}.{event}", take.timer)),
                (
                    "list",
                    "the events of the timer's `generators` record".to_owned(),
                ),
            ],
        ));
    }
    let input = Symbol::new("trigger");
    let Some(row) = rd.facts.route(&p.name, &input, (&take.timer, &event)) else {
        return Err(rd.user_note(
            "Q03301",
            v.span,
            format!(
                "the part facet has no `routes` row from `{}.{event}` to `{}.trigger`",
                take.timer, p.name
            ),
        ));
    };
    Ok((take.timer, event, row.select.clone()))
}

/// The field code whose cycles over the converter's kernel clock are `want`, and `t_conv`.
fn sample_time(rd: &mut Rd<'_>, p: &PeripheralFact, v: &Val, want: &Exact) -> R<(u32, Exact)> {
    let Some(s) = rd.facts.sample(&p.block).cloned() else {
        return Err(Stop::Defect(crate::types::FrontDefect::Internal(
            "sample record".into(),
        )));
    };
    let clock = kernel_clock(rd, p, v.span)?;
    let time = |cycles: &Exact| -> R<Exact> {
        cycles
            .checked_div(&clock)
            .map_err(|e| super::pwm::internal(&e))
    };
    for (code, cycles) in s.cycles.iter().enumerate() {
        if time(cycles)? == *want {
            let convert = s.convert.clone().unwrap_or_else(|| Exact::from_int(0));
            let total = cycles
                .checked_add(&convert)
                .map_err(|e| super::pwm::internal(&e))?;
            return Ok((u32::try_from(code).unwrap_or(u32::MAX), time(&total)?));
        }
    }
    let options: Vec<String> = s
        .cycles
        .iter()
        .filter_map(|c| time(c).ok())
        .map(|t| t.to_shortest_decimal().unwrap_or_else(|_| t.to_canonical()))
        .collect();
    let text = v.span.text(rd.src).to_owned();
    Err(rd.user_note(
        "Q43018",
        v.span,
        format!(
            "`min_sample_time: {text}` is not a sample time of `{}`; the facet gives {} s at this clock",
            p.name,
            options.join(" s, ")
        ),
    ))
}
