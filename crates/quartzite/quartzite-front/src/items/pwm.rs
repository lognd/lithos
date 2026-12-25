//! The PWM claims of the top-level `let` lines: timer, channel and `std.pwm3` (quartzite 5.1a).
//! Each claim is solved here: prescaler, reload, dead-time code and startup compare value.

use regolith_diag::Symbol;
use regolith_num::{Exact, NumError};

use regolith_syntax::Span;

use super::tree::{Arg, Unsup, V, Val};
use super::{Kind, R, Rd, Stop};
use crate::board::timer_function;
use crate::types::{
    FrontDefect, FrontFailure, Let, LetValue, PeripheralFact, Pwm3, PwmCap, PwmChannel, PwmPin,
    PwmTake, TimeCap,
};

/// The `let` value of a PWM form; `None` when `v` is no PWM form.
pub(super) fn read(
    rd: &mut Rd<'_>,
    v: &Val,
    lets: &[Let],
    failed: &[String],
) -> R<Option<LetValue>> {
    match &v.v {
        V::Call(segs, args) if segs.len() == 3 && segs[2] == "claim" => {
            let rest = rd.board_path(segs, v.span)?;
            let name = Symbol::new(rest[0].clone());
            match rd.facts.peripheral(&name) {
                Some(p) if !p.pwm.is_empty() => {
                    let p = p.clone();
                    timer_take(rd, &p, v.span, args, lets).map(|t| Some(LetValue::PwmTimer(t)))
                }
                _ => Ok(None),
            }
        }
        V::Call(segs, args) if segs.len() == 3 && segs[2] == "output" => {
            output_take(rd, segs, args, v.span, lets)?;
            Ok(None)
        }
        V::Call(segs, args) if segs.len() == 2 && segs[0] == "std" && segs[1] == "pwm3" => {
            pwm3(rd, v.span, args, lets, failed).map(|p| Some(LetValue::Pwm3(p)))
        }
        V::Method(base, member, Some(args)) if member == "pwm" => match &base.v {
            V::Call(segs, ch) if segs.len() == 2 && segs[1] == "ch" => {
                let take = timer_handle(rd, &segs[0], base.span, lets, failed)?;
                channel_take(rd, &take, ch, base.span, args, v.span, lets)
                    .map(|c| Some(LetValue::PwmChannel(c)))
            }
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

pub(super) fn unsup(span: Span, form: &str, what: impl Into<String>) -> Stop {
    Unsup::new(form, span, what.into()).into()
}

pub(super) fn internal(e: &NumError) -> Stop {
    Stop::Defect(FrontDefect::Internal(format!("pwm solve: {e:?}")))
}

/// An internal defect with a plain message.
pub(super) fn internal_msg(what: &str) -> Stop {
    Stop::Defect(FrontDefect::Internal(what.to_owned()))
}

pub(super) fn absent(
    rd: &mut Rd<'_>,
    s: Span,
    name: &str,
    layer: &str,
    thing: &str,
    fix: &str,
) -> Stop {
    let part = rd.facts.part().to_string();
    absent_in(rd, s, (name, layer, &part), thing, fix)
}

/// A claim of `name` where the part facet has no peripheral row of that name: `Q07009` when `name` is
/// `<family><digits>` (a `usart2` the part does not declare), else `None` (some other claim form).
pub(super) fn undeclared(
    rd: &mut Rd<'_>,
    s: Span,
    name: &str,
    family: &str,
) -> R<Option<LetValue>> {
    let digits = name.strip_prefix(family).unwrap_or("");
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    Err(absent(
        rd,
        s,
        name,
        "part facet",
        &format!("peripheral row `{name}`"),
        "claim a peripheral the part facet declares",
    ))
}

/// `Q07009` with the owner named: `(name, layer, owner)`.
fn absent_in(
    rd: &mut Rd<'_>,
    s: Span,
    (name, layer, part): (&str, &str, &str),
    thing: &str,
    fix: &str,
) -> Stop {
    let part = part.to_owned();
    rd.user(
        "Q07009",
        s,
        &[
            ("name", name.to_owned()),
            ("layer", layer.to_owned()),
            ("owner", part),
            ("thing", thing.to_owned()),
            (
                "file or carry",
                "the part facts and the board netlist".to_owned(),
            ),
            ("where, if known", "not in this fact set".to_owned()),
            ("spelling that works here", fix.to_owned()),
        ],
    )
}

/// `Q07009` for a sequence startup or the panic path calls and the block does not state (16.1b).
pub(super) fn need(rd: &mut Rd<'_>, s: Span, peripheral: &Symbol, sequence: &str) -> R<()> {
    let Some(block) = rd.facts.peripheral(peripheral).map(|p| p.block.clone()) else {
        return Err(Stop::Defect(FrontDefect::Internal(format!(
            "no peripheral row `{peripheral}`"
        ))));
    };
    if rd.facts.sequence(&block, &Symbol::new(sequence)).is_some() {
        return Ok(());
    }
    Err(absent(
        rd,
        s,
        block.as_str(),
        "part",
        &format!("sequence `{sequence}`"),
        "state the sequence in the block's fact file",
    ))
}

/// `Q07009 hardware_absent: window: <block> has no window register` for a `window p%` on a
/// watchdog whose block states no `window` sequence (quartzite 21.4, feature words).
pub(super) fn need_window(rd: &mut Rd<'_>, s: Span, watchdog: &Symbol) -> R<()> {
    let Some(block) = rd.facts.peripheral(watchdog).map(|p| p.block.clone()) else {
        return Ok(()); // an unresolved watchdog has its own finding
    };
    if rd.facts.sequence(&block, &Symbol::new("window")).is_some() {
        return Ok(());
    }
    Err(absent_in(
        rd,
        s,
        ("window", "block", block.as_str()),
        "a window register",
        "remove `window`, or name a window watchdog on the line",
    ))
}

pub(super) fn twice(rd: &mut Rd<'_>, s: Span, what: String, first: &regolith_diag::Span) -> Stop {
    let site = format!("{}:{}:{}", first.file, first.line, first.col);
    rd.user("Q43001", s, &[("r", what), ("site", site)])
}

/// `Q43001` when the peripheral `name` is already claimed (the span of the first claim is `first`).
pub(super) fn once(
    rd: &mut Rd<'_>,
    at: Span,
    name: &Symbol,
    first: Option<&regolith_diag::Span>,
) -> R<()> {
    let Some(first) = first else {
        return Ok(());
    };
    let alias = rd.alias.clone().unwrap_or_default();
    Err(twice(rd, at, format!("`{alias}.{name}`"), first))
}

/// The named arguments of a claim: each name of `names` at most once and no other argument.
pub(super) fn named<'v>(args: &'v [Arg], names: &[&str], at: Span) -> R<Vec<Option<&'v Arg>>> {
    let mut out = vec![None; names.len()];
    for a in args {
        let i = a
            .name
            .as_deref()
            .and_then(|n| names.iter().position(|x| *x == n));
        match i {
            Some(i) if out[i].is_none() => out[i] = Some(a),
            _ => {
                return Err(unsup(
                    a.name_span.unwrap_or(at),
                    a.name.as_deref().unwrap_or("argument"),
                    format!("this claim reads each of `{}:` once", names.join(":`, `")),
                ));
            }
        }
    }
    Ok(out)
}

/// An interval `a..=b` or `x +/- r`, `r` a percentage or a quantity of the same kind.
fn interval(rd: &mut Rd<'_>, v: &Val, kind: Kind) -> R<(Exact, Exact)> {
    let V::Binary(op, _, l, r) = &v.v else {
        return Err(rd
            .unsupported_val_as(v, "an interval `a..=b` or `x +/- r`")
            .into());
    };
    let num = |e: NumError| internal(&e);
    match op.as_str() {
        "..=" => Ok((rd.qty(l, kind)?, rd.qty(r, kind)?)),
        "+/-" => {
            let mid = rd.qty(l, kind)?;
            let half = match &r.v {
                V::Qty(t) if t.ends_with('%') => {
                    let ratio = rd.qty(r, Kind::Ratio)?;
                    mid.checked_mul(&ratio).map_err(num)?
                }
                _ => rd.qty(r, kind)?,
            };
            Ok((
                mid.checked_sub(&half).map_err(num)?,
                mid.checked_add(&half).map_err(num)?,
            ))
        }
        _ => Err(rd
            .unsupported_val_as(v, "an interval `a..=b` or `x +/- r`")
            .into()),
    }
}

/// The largest integer in `0..=max` not above `x` (0 for a negative `x`).
pub(super) fn floor(x: &Exact, max: i64) -> i64 {
    let (mut lo, mut hi) = (0, max);
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if Exact::from_int(mid) <= *x {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

fn distance(a: &Exact, b: &Exact) -> Result<Exact, NumError> {
    if a > b {
        a.checked_sub(b)
    } else {
        b.checked_sub(a)
    }
}

/// The bits of the counter a timer's `time_source:` states; 16 when it states none (RM0440 30.3).
fn counter_bits(p: &PeripheralFact) -> u8 {
    p.time_source
        .iter()
        .find_map(|c| match c {
            TimeCap::Counter { width } => Some((*width).clamp(1, 32)),
            _ => None,
        })
        .unwrap_or(16)
}

/// Prescaler register, reload register and frequency of the representable rate inside
/// `[lo, hi]` nearest the midpoint, ties to the larger rate, then the smaller prescaler.
fn solve_rate(
    clock: &Exact,
    center: bool,
    bits: u8,
    lo: &Exact,
    hi: &Exact,
) -> Result<Option<(u32, u32, Exact)>, NumError> {
    let mid = lo.checked_add(hi)?.checked_div(&Exact::from_int(2))?;
    if mid.signum() <= 0 || lo > hi {
        return Ok(None);
    }
    // Counts per period: `2 * ARR` center aligned, `ARR + 1` edge aligned.
    let top = 1_i64 << bits;
    let (step, n_min, n_max) = if center { (2, 1, top - 1) } else { (1, 2, top) };
    let mut best: Option<(Exact, u32, u32, Exact)> = None;
    for psc in 0..=65_535_i64 {
        let tick = clock.checked_div(&Exact::from_int(step * (psc + 1)))?;
        let fastest = tick.checked_div(&Exact::from_int(n_min))?;
        if fastest < *lo {
            break;
        }
        let near = floor(&tick.checked_div(&mid)?, n_max);
        for n in [near, near + 1] {
            // The nearest reload inside the interval: step toward it from the ideal.
            let mut n = n.clamp(n_min, n_max);
            let f_of = |n: i64| tick.checked_div(&Exact::from_int(n));
            if f_of(n)? > *hi {
                n = (floor(&tick.checked_div(hi)?, n_max) + 1).clamp(n_min, n_max);
                if f_of(n - 1).is_ok_and(|f| f <= *hi && n > n_min) {
                    n -= 1;
                }
            } else if f_of(n)? < *lo {
                n = floor(&tick.checked_div(lo)?, n_max).clamp(n_min, n_max);
            }
            let f = f_of(n)?;
            if f < *lo || f > *hi {
                continue;
            }
            let dev = distance(&f, &mid)?;
            let better = best
                .as_ref()
                .is_none_or(|b| dev < b.0 || (dev == b.0 && f > b.3));
            if better {
                let arr = if center { n } else { n - 1 };
                best = Some((
                    dev,
                    u32::try_from(psc).unwrap_or(u32::MAX),
                    u32::try_from(arr).unwrap_or(u32::MAX),
                    f,
                ));
            }
        }
        if best.as_ref().is_some_and(|b| b.0.is_zero()) {
            break;
        }
    }
    Ok(best.map(|b| (b.1, b.2, b.3)))
}

/// The clock that feeds the counter of `p`, at the core clock of the board's `run` state: the
/// midpoint of its band.
pub(super) fn kernel_clock(rd: &mut Rd<'_>, p: &PeripheralFact, s: Span) -> R<Exact> {
    let (lo, hi) = kernel_band(rd, p, s)?;
    lo.checked_add(&hi)
        .and_then(|x| x.checked_div(&Exact::from_int(2)))
        .map_err(|e| internal(&e))
}

/// The band `(lo, hi)` of the clock that feeds `p`, at the core clock of the board's `run` state.
pub(super) fn kernel_band(rd: &mut Rd<'_>, p: &PeripheralFact, s: Span) -> R<(Exact, Exact)> {
    let hz = match rd.board.sysclk_hz() {
        Ok(Some(hz)) => hz,
        Ok(None) => return Err(unsup(s, "claim", "PWM on the reset clock is not built")),
        Err(FrontFailure::Defect(FrontDefect::Unsupported(what))) => {
            return Err(unsup(s, "claim", format!("{what} is not built")));
        }
        Err(FrontFailure::User(ds)) => {
            rd.diags.extend(ds);
            return Err(Stop::User);
        }
        Err(FrontFailure::Defect(d)) => return Err(Stop::Defect(d)),
    };
    let clock = match rd.facts.clock_plan(&hz) {
        Ok(plan) => plan
            .clocks
            .iter()
            .find(|c| Some(&c.name) == p.kernel.as_ref())
            .map(|c| (c.lo_hz.clone(), c.hi_hz.clone())),
        Err(ds) => {
            rd.diags.extend(ds);
            return Err(Stop::User);
        }
    };
    let Some((lo, hi)) = clock else {
        return Err(absent(
            rd,
            s,
            p.name.as_str(),
            "part",
            "kernel clock in the solved clock entry",
            "state the timer's `kernel:` clock in the `clock_solved` entry",
        ));
    };
    Ok((lo, hi))
}

fn word_of<'v>(rd: &Rd<'_>, a: &'v Arg, words: &[&str]) -> R<&'v str> {
    match &a.val.v {
        V::Dot(w) if words.contains(&w.as_str()) => Ok(w),
        _ => Err(rd
            .unsupported_val_as(&a.val, &format!("`.{}`", words.join("` or `.")))
            .into()),
    }
}

/// `board.<tim>.claim(at:, count:, repeat:, break:)`.
#[allow(clippy::too_many_lines)] // one argument after another, each with its refusal
fn timer_take(
    rd: &mut Rd<'_>,
    p: &PeripheralFact,
    span: Span,
    args: &[Arg],
    lets: &[Let],
) -> R<PwmTake> {
    let timer = p.name.clone();
    if let Some(first) = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::PwmTimer(t) if t.timer == timer))
    {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(twice(rd, span, format!("`{alias}.{timer}`"), &first.span));
    }
    let [at, count, repeat, brk] = named(args, &["at", "count", "repeat", "break"], span)?[..]
    else {
        return Err(Stop::Defect(FrontDefect::Internal(
            "claim arguments".into(),
        )));
    };
    let (Some(at), Some(count)) = (at, count) else {
        return Err(unsup(
            span,
            "claim",
            "a timer claim states `at:` and `count:`",
        ));
    };
    let center = word_of(rd, count, &["center", "edge"])? == "center";
    if center && !p.pwm.contains(&PwmCap::Center) {
        return Err(absent(
            rd,
            count.val.span,
            timer.as_str(),
            "part",
            "center-aligned count",
            "write `count: .edge`",
        ));
    }
    let brk = match brk {
        None => false,
        Some(a) => {
            if word_of(rd, a, &["outputs_disabled", "idle_levels"])? == "idle_levels" {
                return Err(unsup(a.val.span, "break", "`.idle_levels` is not built"));
            }
            if !p.pwm.contains(&PwmCap::Break) {
                return Err(absent(
                    rd,
                    a.val.span,
                    timer.as_str(),
                    "part",
                    "break input",
                    "delete `break:`",
                ));
            }
            true
        }
    };
    let repeat_n = match repeat {
        None => 1,
        Some(a) => match a.val.v {
            V::Int(n) if (1..=65_536).contains(&n) => u32::try_from(n).unwrap_or(1),
            _ => return Err(rd.unsupported_val_as(&a.val, "a count from 1").into()),
        },
    };
    let width = p.pwm.iter().find_map(|c| match c {
        PwmCap::Repeat { width } => Some(*width),
        _ => None,
    });
    // One update per period center aligned takes a repetition value of 1 (RM0440 29.4).
    let rcr = if center {
        2 * repeat_n - 1
    } else {
        repeat_n - 1
    };
    if rcr != 0 && width.is_none_or(|w| w < 32 && rcr >> w != 0) {
        return Err(absent(
            rd,
            repeat.map_or(span, |a| a.val.span),
            timer.as_str(),
            "part",
            &format!("repetition counter holding {rcr}"),
            "write a smaller `repeat:` or `count: .edge`",
        ));
    }
    let (lo, hi) = interval(rd, &at.val, Kind::Freq)?;
    let clock = kernel_clock(rd, p, at.val.span)?;
    let Some((psc, arr, hz)) =
        solve_rate(&clock, center, counter_bits(p), &lo, &hi).map_err(|e| internal(&e))?
    else {
        let text = at.val.span.text(rd.src).to_owned();
        return Err(rd.user(
            "Q43016",
            at.val.span,
            &[("t", timer.to_string()), ("interval", text)],
        ));
    };
    let needed = [
        Some("start"),
        Some("repeat"),
        Some("outputs_on"),
        center.then_some("center"),
        brk.then_some("break_off"),
    ];
    for sequence in needed.into_iter().flatten() {
        need(rd, span, &timer, sequence)?;
    }
    Ok(PwmTake {
        timer,
        center,
        repeat: repeat_n,
        brk,
        psc,
        arr,
        rcr,
        hz,
    })
}

/// The timer claim that the handle `name` holds.
pub(super) fn timer_handle(
    rd: &mut Rd<'_>,
    name: &str,
    span: Span,
    lets: &[Let],
    failed: &[String],
) -> R<PwmTake> {
    match lets.iter().find(|l| l.name.as_str() == name) {
        Some(Let {
            value: LetValue::PwmTimer(t),
            ..
        }) => Ok(t.clone()),
        None if failed.iter().any(|f| f == name) => Err(Stop::User),
        _ => Err(rd.unresolved(name, span)),
    }
}

/// A net resolved to a timer pin (quartzite 5.1a rule 4, decision D6).
struct Reach {
    named: Symbol,
    pin: PwmPin,
    part_pin: Symbol,
    function: Symbol,
    channel: u8,
    complement: bool,
    bridge: Option<Symbol>,
}

/// `board.<net>` on `timer`: the MCU member of the driver's input net when `<net>` is a gate net
/// of a bridge or chopper, else its own. `None`: the net reaches no pin of the timer.
fn reach(rd: &Rd<'_>, net: &Symbol, timer: &Symbol) -> Option<Reach> {
    let role = rd.board.roles().iter().find(|r| r.gates.contains(net));
    let through = role.and_then(|r| r.pwm.as_ref()).unwrap_or(net);
    rd.board
        .timer_pins()
        .iter()
        .filter(|t| &t.net == through || &t.net == net)
        .find_map(|t| {
            let (tim, channel, complement) = timer_function(t.function.as_str())?;
            (tim == timer.as_str()).then(|| Reach {
                named: net.clone(),
                pin: PwmPin {
                    net: t.net.clone(),
                    port: t.port.clone(),
                    bit: t.bit,
                    af: 0,
                },
                part_pin: t.pin.clone(),
                function: t.function.clone(),
                channel,
                complement,
                bridge: role.map(|r| r.instance.clone()),
            })
        })
}

fn split(rd: &mut Rd<'_>, s: Span, net: &Symbol, other: &Symbol, held: (&Symbol, u8)) -> Stop {
    let alias = rd.alias.clone().unwrap_or_default();
    let (timer, ch) = held;
    rd.user_note(
        "Q43003",
        s,
        format!(
            "`{alias}.{net}` is the pair pin of `{alias}.{other}`, claimed by {timer}.ch({ch}); \
             claim both with `out:` and `out_n:` of that channel"
        ),
    )
}

/// The channel claim that holds channel `ch` of `timer`.
fn holder<'l>(lets: &'l [Let], timer: &Symbol, ch: u8) -> Option<(&'l Let, &'l PwmChannel)> {
    lets.iter().find_map(|l| match &l.value {
        LetValue::PwmChannel(c) if c.timer == *timer && c.channel == ch => Some((l, c)),
        _ => None,
    })
}

/// The pin of `out:` or `out_n:` of channel `ch`.
fn out_pin(
    rd: &mut Rd<'_>,
    a: &Arg,
    take: &PwmTake,
    ch: u8,
    complement: bool,
    lets: &[Let],
) -> R<Reach> {
    let span = a.val.span;
    let net = rd.board_name(&a.val)?;
    if !rd.board.is_net(&net) {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(rd.unresolved(&format!("{alias}.{net}"), span));
    }
    let timer = &take.timer;
    let Some(mut r) = reach(rd, &net, timer) else {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(rd.unresolved(&format!("{alias}.{net}"), span));
    };
    if r.channel != ch
        && r.complement
        && let Some((_, held)) = holder(lets, timer, r.channel)
    {
        let other = held.named[0].clone();
        return Err(split(rd, span, &net, &other, (timer, r.channel)));
    }
    if r.channel != ch || r.complement != complement {
        let want = format!("{timer}.ch{ch}{}", if complement { "n" } else { "" });
        return Err(absent(
            rd,
            span,
            &format!("{}.{}", rd.board.mcu(), r.part_pin),
            "board",
            &format!("function {want} on net {net} (it is {})", r.function),
            "name a net wired to that function of the channel",
        ));
    }
    let Some(af) = rd.facts.pin_af(&r.part_pin, &r.function) else {
        let pin = r.part_pin.to_string();
        return Err(absent(
            rd,
            span,
            &pin,
            "part",
            &format!("alternate function {}", r.function),
            "wire the net to a pin whose `af` record states the function",
        ));
    };
    r.pin.af = af;
    Ok(r)
}

/// The dead-time field code and tick count inside `[lo, hi]` nearest the midpoint, ties to the
/// longer.
fn solve_dead(
    rd: &Rd<'_>,
    block: &Symbol,
    clock: &Exact,
    lo: &Exact,
    hi: &Exact,
) -> Result<Option<(u32, u32, Exact)>, NumError> {
    let Some(grid) = rd.facts.dead_time(block) else {
        return Ok(None);
    };
    let mid = lo.checked_add(hi)?.checked_div(&Exact::from_int(2))?;
    let mut best: Option<(Exact, u32, u32, Exact)> = None;
    for seg in &grid.segments {
        for code in seg.code_lo..=seg.code_hi {
            let ticks = seg.first + (code - seg.code_lo) * seg.step;
            let (Ok(code), Ok(ticks)) = (u32::try_from(code), u32::try_from(ticks)) else {
                continue;
            };
            let t = Exact::from_int(i64::from(ticks)).checked_div(clock)?;
            if t < *lo || t > *hi {
                continue;
            }
            let dev = distance(&t, &mid)?;
            if best
                .as_ref()
                .is_none_or(|b| dev < b.0 || (dev == b.0 && t > b.3))
            {
                best = Some((dev, code, ticks, t));
            }
        }
    }
    Ok(best.map(|b| (b.1, b.2, b.3)))
}

/// A duty or clamp literal, `0%..=100%`.
pub(super) fn ratio(rd: &mut Rd<'_>, v: &Val) -> R<Exact> {
    let r = rd.qty(v, Kind::Ratio)?;
    if r.signum() < 0 || r > Exact::one() {
        // Q25513 duty_out_of_range: a constant duty is a ratio of 0% to 100%, and no run-time
        // clamp is written for a value known at compile time (N14-L491)
        return Err(rd.user_note(
            "Q25513",
            v.span,
            "a constant duty is outside 0% to 100%; a constant is refused, a run-time `pct<u16>` duty is clamped at the port"
                .to_owned(),
        ));
    }
    Ok(r)
}

/// The compare value of `duty`: the nearest count; `100%` is one past the reload.
///
/// # Errors
/// A `NumError` when the product leaves the exact range.
pub fn compare(duty: &Exact, take: &PwmTake) -> Result<u32, NumError> {
    if *duty == Exact::one() {
        return Ok(take.arr + 1);
    }
    let counts = i64::from(take.arr) + i64::from(!take.center);
    let x = duty
        .checked_mul(&Exact::from_int(counts))?
        .checked_add(&Exact::ratio(1, 2)?)?;
    Ok(u32::try_from(floor(&x, counts)).unwrap_or(u32::MAX))
}

/// `<timer>.ch(n).pwm(out:, out_n:, dead_time:, duty:)`.
#[allow(clippy::too_many_lines)] // one argument after another, each with its refusal
fn channel_take(
    rd: &mut Rd<'_>,
    take: &PwmTake,
    ch: &[Arg],
    ch_span: Span,
    args: &[Arg],
    span: Span,
    lets: &[Let],
) -> R<PwmChannel> {
    let Some(p) = rd.facts.peripheral(&take.timer).cloned() else {
        return Err(Stop::Defect(FrontDefect::Internal("claimed timer".into())));
    };
    let timer = take.timer.clone();
    let (mut channels, mut pairs) = (0, 0);
    for c in &p.pwm {
        match c {
            PwmCap::Channels(n) => channels = *n,
            PwmCap::Complementary(n) => pairs = *n,
            _ => {}
        }
    }
    let ch = match ch {
        [a] if a.name.is_none() => match a.val.v {
            V::Int(n) => u8::try_from(n).unwrap_or(u8::MAX),
            _ => return Err(rd.unsupported_val_as(&a.val, "a channel number").into()),
        },
        _ => return Err(unsup(ch_span, "ch", "`ch(n)` takes one channel number")),
    };
    if ch == 0 || ch > channels {
        return Err(absent(
            rd,
            ch_span,
            timer.as_str(),
            "part",
            &format!("channel {ch}"),
            &format!("write a channel from 1 to {channels}"),
        ));
    }
    if let Some((first, _)) = holder(lets, &timer, ch) {
        return Err(twice(
            rd,
            ch_span,
            format!("`{timer}.ch({ch})`"),
            &first.span,
        ));
    }
    let [out, out_n, dead_time, duty] =
        named(args, &["out", "out_n", "dead_time", "duty"], span)?[..]
    else {
        return Err(Stop::Defect(FrontDefect::Internal(
            "claim arguments".into(),
        )));
    };
    let Some(out) = out else {
        return Err(unsup(span, "pwm", "a channel claim states `out:`"));
    };
    if let Some(n) = out_n {
        let at = n.name_span.unwrap_or(n.val.span);
        if dead_time.is_none() {
            return Err(rd.user_note(
                "Q43015",
                at,
                "`out_n:` makes a complementary pair and needs `dead_time:`".to_owned(),
            ));
        }
        if ch > pairs {
            return Err(absent(
                rd,
                at,
                timer.as_str(),
                "part",
                &format!("complementary output on channel {ch}"),
                "delete `out_n:`",
            ));
        }
    } else if let Some(d) = dead_time {
        return Err(unsup(
            d.val.span,
            "dead_time",
            "`dead_time:` without `out_n:` is not built",
        ));
    }
    let main = out_pin(rd, out, take, ch, false, lets)?;
    let pair = out_n
        .map(|n| out_pin(rd, n, take, ch, true, lets))
        .transpose()?;
    let bridge = match (&main.bridge, pair.as_ref().and_then(|p| p.bridge.as_ref())) {
        (Some(a), Some(b)) if a != b => {
            return Err(unsup(span, "pwm", "a pair across two bridges is not built"));
        }
        (a, b) => a.clone().or_else(|| b.cloned()),
    };
    let (mut dead, mut dead_s) = (None, None);
    if let Some(d) = dead_time {
        let (lo, hi) = interval(rd, &d.val, Kind::Time)?;
        let clock = kernel_clock(rd, &p, d.val.span)?;
        let Some((code, ticks, t)) =
            solve_dead(rd, &p.block, &clock, &lo, &hi).map_err(|e| internal(&e))?
        else {
            let text = d.val.span.text(rd.src).to_owned();
            return Err(rd.user("Q43017", d.val.span, &[("interval", text)]));
        };
        // One dead-time field serves every channel of the timer.
        let other = lets.iter().find_map(|l| match &l.value {
            LetValue::PwmChannel(c) if c.timer == timer => c.dead,
            _ => None,
        });
        if other.is_some_and(|o| o.0 != code) {
            return Err(unsup(
                d.val.span,
                "dead_time",
                "two dead times on one timer are not built",
            ));
        }
        dead = Some((code, ticks));
        dead_s = Some(t);
    }
    let duty = match duty {
        Some(a) => ratio(rd, &a.val)?,
        None => Exact::zero(),
    };
    let suffix = if pair.is_some() { "_pair" } else { "" };
    need(rd, ch_span, &timer, &format!("channel{ch}{suffix}"))?;
    for r in std::iter::once(&main).chain(&pair) {
        let mode = if r.pin.bit < 8 {
            "mode_af"
        } else {
            "mode_af_high"
        };
        need(rd, span, &r.pin.port, mode)?;
    }
    let mut named = vec![main.named.clone()];
    named.extend(pair.as_ref().map(|p| p.named.clone()));
    Ok(PwmChannel {
        timer,
        channel: ch,
        out: main.pin,
        out_n: pair.map(|p| p.pin),
        dead,
        dead_time: dead_s,
        bridge,
        compare: compare(&duty, take).map_err(|e| internal(&e))?,
        named,
    })
}

/// `std.pwm3(a, b, c, max:)`.
fn pwm3(rd: &mut Rd<'_>, span: Span, args: &[Arg], lets: &[Let], failed: &[String]) -> R<Pwm3> {
    const SHAPE: &str = "`std.pwm3(a, b, c)` or `std.pwm3(a, b, c, max: <pct>)`";
    let (three, max) = match args {
        [a, b, c] => ([a, b, c], None),
        [a, b, c, m] if m.name.as_deref() == Some("max") => ([a, b, c], Some(m)),
        _ => return Err(unsup(span, "pwm3", SHAPE)),
    };
    let mut channels = Vec::new();
    let mut timer = None;
    for a in three {
        let (None, V::Word(w)) = (&a.name, &a.val.v) else {
            return Err(unsup(a.val.span, "pwm3", SHAPE));
        };
        let held = match lets.iter().find(|l| l.name.as_str() == w) {
            Some(Let {
                value: LetValue::PwmChannel(c),
                ..
            }) => c,
            None if failed.iter().any(|f| f == w) => return Err(Stop::User),
            _ => return Err(rd.unresolved(w, a.val.span)),
        };
        let name = Symbol::new(w.clone());
        let used = lets
            .iter()
            .any(|l| matches!(&l.value, LetValue::Pwm3(p) if p.channels.contains(&name)));
        if used || channels.contains(&name) {
            return Err(rd.user_note(
                "Q43005",
                a.val.span,
                format!("`{w}` is used twice; a channel handle belongs to one `pwm3` place"),
            ));
        }
        if timer
            .replace(held.timer.clone())
            .is_some_and(|t| t != held.timer)
        {
            return Err(unsup(
                a.val.span,
                "pwm3",
                "channels of two timers are not built",
            ));
        }
        channels.push(name);
    }
    let max = match max {
        Some(a) => ratio(rd, &a.val)?,
        None => Exact::one(),
    };
    let channels = <[Symbol; 3]>::try_from(channels)
        .map_err(|_| Stop::Defect(FrontDefect::Internal("pwm3 channels".into())))?;
    Ok(Pwm3 { channels, max })
}

/// `board.<net>.output(..)`: refused as `Q43003` when the net is the other pin of a pair a
/// channel holds; an output claim is otherwise not built.
fn output_take(rd: &mut Rd<'_>, segs: &[String], _args: &[Arg], span: Span, lets: &[Let]) -> R<()> {
    let rest = rd.board_path(&segs[..2], span)?;
    let net = Symbol::new(rest[0].clone());
    for l in lets {
        let LetValue::PwmTimer(t) = &l.value else {
            continue;
        };
        let Some(r) = reach(rd, &net, &t.timer) else {
            continue;
        };
        if let Some((_, c)) = holder(lets, &t.timer, r.channel)
            && !c.named.contains(&net)
        {
            let other = c.named[0].clone();
            return Err(split(rd, span, &net, &other, (&t.timer, r.channel)));
        }
    }
    Ok(())
}
