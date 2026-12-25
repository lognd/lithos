//! The serial port claim of a top-level `let`: `board.<usart>.claim(baud:, frame:, tx_queue:, tx:, rx:)`
//! (quartzite 19.1). The claim is solved here: the baud rate divisor from the peripheral's kernel
//! clock, the frame bits and the pins. It lowers to the port's init only; the transmit queue, the
//! interrupts and every use of the handle are not built (the transmit path is R4).

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::pwm::{absent, floor, kernel_clock, named, need, twice, undeclared, unsup};
use super::tree::{Arg, V, Val};
use super::{R, Rd, Stop};
use crate::types::{Let, LetValue, PeripheralFact, PwmPin, UartParity, UsartTake};

/// The baud error the profile allows, in percent (quartzite 11.1, B11.1: 2% by default).
const LIMIT_PCT: u128 = 2;
/// The smallest baud rate register value at 16x oversampling (RM0440 40.8.4: BRR >= 16).
const BRR_MIN: u128 = 16;

/// The `let` value of `board.<usart>.claim(..)`; `None` when `v` is no serial claim.
pub(super) fn read(rd: &mut Rd<'_>, v: &Val, lets: &[Let]) -> R<Option<LetValue>> {
    let Some(rest) = take_path(rd, v)? else {
        return Ok(None);
    };
    let name = Symbol::new(rest[0].clone());
    let Some(part) = rd.facts.peripheral(&name).cloned() else {
        return undeclared(rd, v.span, name.as_str(), "usart");
    };
    if !name.as_str().starts_with("usart") {
        return Ok(None);
    }
    if let Some(first) = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::Usart(u) if u.peripheral == name))
    {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(twice(rd, v.span, format!("`{alias}.{name}`"), &first.span));
    }
    let V::Call(_, args) = &v.v else {
        return Ok(None);
    };
    take(rd, &part, v.span, args).map(|t| Some(LetValue::Usart(t)))
}

/// The path under the board of a `board.<name>.claim(..)` call, or `None` for any other value.
pub(super) fn take_path<'v>(rd: &mut Rd<'_>, v: &'v Val) -> R<Option<&'v [String]>> {
    match &v.v {
        V::Call(segs, _) if segs.len() == 3 && segs[2] == "claim" => {
            rd.board_path(segs, v.span).map(Some)
        }
        _ => Ok(None),
    }
}

/// The refusal of a `frame:` value that is no `.<data><parity><stop>` word.
fn form_error(rd: &Rd<'_>, arg: &Arg) -> Stop {
    rd.unsupported_val_as(&arg.val, "a frame like `.8n1`, `.7e1` or `.8e2`")
        .into()
}

/// The word of a `frame:` argument, `.8n1`: data bits, parity letter, stop bits.
fn frame(rd: &Rd<'_>, arg: &Arg) -> R<(u8, UartParity, u8)> {
    let V::Dot(text) = &arg.val.v else {
        return Err(form_error(rd, arg));
    };
    let bytes = text.as_bytes();
    let [d, p, s] = bytes else {
        return Err(form_error(rd, arg));
    };
    let parity = match p {
        b'n' => UartParity::None,
        b'e' => UartParity::Even,
        b'o' => UartParity::Odd,
        _ => return Err(form_error(rd, arg)),
    };
    let (data, stop) = (d.wrapping_sub(b'0'), s.wrapping_sub(b'0'));
    in_hardware(arg.val.span, text, data, parity, stop)?;
    Ok((data, parity, stop))
}

/// The frames the block builds: 7 to 9 data bits, 1 or 2 stop bits, a word of at most 9 bits.
fn in_hardware(at: Span, text: &str, data: u8, parity: UartParity, stop: u8) -> R<()> {
    // The word the hardware counts holds the parity bit: 9 data bits and a parity bit make ten.
    let word = data + u8::from(parity != UartParity::None);
    if (7..=9).contains(&data) && (1..=2).contains(&stop) && word <= 9 {
        return Ok(());
    }
    Err(unsup(
        at,
        "frame",
        format!(
            "frame `.{text}`: this toolchain builds 7 to 9 data bits (a word of at most 9 bits with the parity bit) and 1 or 2 stop bits"
        ),
    ))
}

/// A pin argument `tx: board.pa9`, with the alternate function the part states for `usart.<dir>`.
fn pin(rd: &mut Rd<'_>, usart: &Symbol, dir: &str, a: &Arg) -> R<PwmPin> {
    let named = rd.board_name(&a.val)?;
    // A board net names the MCU pin it is wired to; an MCU pin name is taken as itself.
    let net = rd.board.mcu_pin(&named).cloned().unwrap_or(named);
    let function = Symbol::new(format!("{usart}.{dir}"));
    let Some((port, bit)) = rd.facts.pin(&net).map(|(p, b)| (p.clone(), b)) else {
        return Err(absent(
            rd,
            a.val.span,
            net.as_str(),
            "part",
            "a pin of the part",
            "name an MCU pin of the board, `board.pa9`",
        ));
    };
    let Some(af) = rd.facts.pin_af(&net, &function) else {
        return Err(absent(
            rd,
            a.val.span,
            net.as_str(),
            "part",
            &format!("alternate function {function}"),
            "name a pin whose `af` record states the function",
        ));
    };
    Ok(PwmPin { net, port, bit, af })
}

/// The baud rate register value for `baud` on `fck`, or the note of `Q06101`.
fn divisor(fck: u128, baud: u128) -> Result<u128, String> {
    let lo = fck / baud;
    let err = |brr: u128| -> u128 { fck.abs_diff(baud * brr) * 1_000_000 / (baud * brr) };
    let ok = |brr: u128| brr >= BRR_MIN && err(brr) <= LIMIT_PCT * 10_000;
    let best = [lo, lo + 1]
        .into_iter()
        .filter(|b| *b >= BRR_MIN)
        .min_by_key(|b| err(*b));
    if let Some(b) = best.filter(|b| ok(*b)) {
        return Ok(b);
    }
    let show = |b: u128| {
        let e = err(b);
        format!(
            "{} (brr={b}), error {}.{}%",
            fck / b,
            e / 10_000,
            e % 10_000 / 1000
        )
    };
    let options: Vec<String> = [lo, lo + 1]
        .into_iter()
        .filter(|b| *b >= BRR_MIN)
        .map(show)
        .collect();
    let achievable = if options.is_empty() {
        format!(
            "none: the kernel clock {fck} Hz allows at most {} baud",
            fck / BRR_MIN
        )
    } else {
        options.join(" or ")
    };
    Err(format!(
        "baud {baud} is unreachable from the {fck} Hz kernel clock: achievable {achievable}; limit {LIMIT_PCT}% (profile)"
    ))
}

/// The integer hertz of the kernel clock, rounded down.
fn hertz(rd: &mut Rd<'_>, p: &PeripheralFact, span: Span) -> R<u128> {
    let clock = kernel_clock(rd, p, span)?;
    Ok(u128::try_from(floor(&clock, i64::from(u32::MAX))).unwrap_or(0))
}

/// `board.<usart>.claim(baud:, frame:, tx_queue:, tx:, rx:)`.
fn take(rd: &mut Rd<'_>, p: &PeripheralFact, span: Span, args: &[Arg]) -> R<UsartTake> {
    let name = p.name.clone();
    let [baud, fr, queue, tx, rx] =
        named(args, &["baud", "frame", "tx_queue", "tx", "rx"], span)?[..]
    else {
        return Err(unsup(span, "claim", "unreachable: five names"));
    };
    // Bus parameters are written (19.1): each missing one is its own finding, all of them listed.
    let mut missing = false;
    if fr.is_none() {
        rd.user_note(
            "Q07206",
            span,
            format!("{name}: frame unspecified; write frame: .8n1, .7e1, .. (stage 0)"),
        );
        missing = true;
    }
    if queue.is_none() {
        rd.user_note(
            "Q07211",
            span,
            format!("{name}: tx_queue unspecified; write tx_queue: n"),
        );
        missing = true;
    }
    if missing {
        return Err(super::Stop::User);
    }
    let (Some(baud), Some(fr), Some(queue)) = (baud, fr, queue) else {
        return Err(unsup(
            span,
            "claim",
            "a serial claim states `baud:`, `frame:` and `tx_queue:`",
        ));
    };
    if tx.is_none() && rx.is_none() {
        return Err(unsup(
            span,
            "claim",
            "a serial claim states `tx:` or `rx:` or both: a port with neither has no pin to drive",
        ));
    }
    let count = |rd: &Rd<'_>, a: &Arg, what: &str| -> R<u32> {
        match a.val.v {
            V::Int(n) if n > 0 => {
                u32::try_from(n).map_err(|_| rd.unsupported_val_as(&a.val, what).into())
            }
            _ => Err(rd.unsupported_val_as(&a.val, what).into()),
        }
    };
    let baud_bps = count(rd, baud, "a baud rate in bits per second, `baud: 115_200`")?;
    let tx_queue = count(rd, queue, "a queue length of at least 1, `tx_queue: 64`")?;
    let (data_bits, parity, stop_bits) = frame(rd, fr)?;
    need(rd, span, &name, "start_uart")?;
    let tx = tx.map(|a| pin(rd, &name, "tx", a)).transpose()?;
    let rx = rx.map(|a| pin(rd, &name, "rx", a)).transpose()?;
    let fck = hertz(rd, p, span)?;
    let brr = match divisor(fck, u128::from(baud_bps)) {
        Ok(b) => b,
        Err(note) => return Err(rd.user_note("Q06101", baud.val.span, note)),
    };
    Ok(UsartTake {
        peripheral: name,
        baud: baud_bps,
        actual_baud: u32::try_from(fck / brr).unwrap_or(u32::MAX),
        brr: u32::try_from(brr).unwrap_or(u32::MAX),
        data_bits,
        parity,
        stop_bits,
        tx_queue,
        tx,
        rx,
    })
}
