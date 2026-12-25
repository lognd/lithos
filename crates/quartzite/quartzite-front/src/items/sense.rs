//! The converter channel reads of a top-level `let`: `<adc>.ch(n).sense(from: board.<chain>, ..)`
//! (quartzite 12.1). The chain is a sense chain of the board; its `adc` stage fixes the converter
//! and the channel (decision N14-Q286), so the claim only has to agree with it.

use regolith_diag::Symbol;

use super::pwm::{named, twice, unsup};
use super::tree::{V, Val};
use super::{Kind, R, Rd, Stop};
use crate::types::{AdcTake, Let, LetValue, SenseTake};

/// The `let` value of a channel read; `None` when `v` is no `sense` form.
pub(super) fn read(
    rd: &mut Rd<'_>,
    v: &Val,
    lets: &[Let],
    failed: &[String],
) -> R<Option<LetValue>> {
    let V::Method(base, member, Some(args)) = &v.v else {
        return Ok(None);
    };
    let V::Call(segs, ch) = &base.v else {
        return Ok(None);
    };
    if member != "sense" || segs.len() != 2 || segs[1] != "ch" {
        return Ok(None);
    }
    let take = converter_handle(rd, &segs[0], base.span, lets, failed)?;
    let channel = match &ch[..] {
        [a] if a.name.is_none() => match a.val.v {
            V::Int(n) => u8::try_from(n).unwrap_or(u8::MAX),
            _ => return Err(rd.unsupported_val_as(&a.val, "a channel number").into()),
        },
        _ => return Err(unsup(base.span, "ch", "`ch(n)` takes one channel number")),
    };
    let converter = take.converter;
    if let Some(first) = lets.iter().find(|l| {
        matches!(&l.value, LetValue::Sense(s) if s.converter == converter && s.channel == channel)
    }) {
        return Err(twice(
            rd,
            base.span,
            format!("`{converter}.ch({channel})`"),
            &first.span,
        ));
    }
    let [from, bandwidth, margin] =
        named(args, &["from", "bandwidth", "alias_margin"], v.span)?[..]
    else {
        return Err(unsup(
            v.span,
            "sense",
            "a sense reads three named arguments",
        ));
    };
    let (Some(from), Some(bandwidth), Some(margin)) = (from, bandwidth, margin) else {
        return Err(unsup(
            v.span,
            "sense",
            "a channel read states `from:`, `bandwidth:` and `alias_margin:`",
        ));
    };
    let V::Path(path) = &from.val.v else {
        return Err(rd
            .unsupported_val_as(&from.val, "a sense chain of the board, `board.v_bus`")
            .into());
    };
    let rest = rd.board_path(path, from.val.span)?;
    let chain_name = Symbol::new(rest.join("."));
    let Some(chain) = rd
        .board
        .sense_chains()
        .iter()
        .find(|c| c.name == chain_name)
        .cloned()
    else {
        return Err(rd.unresolved(&path.join("."), from.val.span));
    };
    if chain.adc_block != converter || chain.adc_channel != channel {
        return Err(rd.user_note(
            "Q03501",
            from.val.span,
            format!(
                "the sense chain `{}` ends at `{}.ch({})` on `{}`, not at `{converter}.ch({channel})`",
                chain.name, chain.adc_block, chain.adc_channel, chain.pin
            ),
        ));
    }
    let bandwidth_hz = rd.qty(&bandwidth.val, Kind::Freq)?;
    let alias_margin_db = rd.qty(&margin.val, Kind::Ratio)?;
    Ok(Some(LetValue::Sense(SenseTake {
        chain: chain.name,
        converter,
        channel,
        pin: chain.pin,
        bandwidth_hz,
        alias_margin_db,
    })))
}

/// The converter claim a `sense` reads from, named by its `let`.
fn converter_handle(
    rd: &mut Rd<'_>,
    name: &str,
    span: regolith_syntax::Span,
    lets: &[Let],
    failed: &[String],
) -> R<AdcTake> {
    match lets.iter().find(|l| l.name.as_str() == name) {
        Some(Let {
            value: LetValue::AdcTake(t),
            ..
        }) => Ok(t.clone()),
        None if failed.iter().any(|f| f == name) => Err(Stop::User),
        _ => Err(rd.unresolved(name, span)),
    }
}
