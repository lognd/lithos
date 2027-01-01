//! The headers of the operations of `std` (15.1, 19.1, 19.1a): one table says, for each method of a
//! handle, what it takes, what it gives, the states of its receiver it may be called in, and whether
//! it `waits`. The readers of the bodies take their method words from it, and a message about an
//! unknown method lists the rows of the type. The drivers of area H add their rows here.

use crate::types::ParamTy;

/// The type of the receiver of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recv {
    /// `Pin[Output]`.
    PinOutput,
    /// `Pin[Input]`.
    PinInput,
    /// `Sensor<Q>`.
    Sensor,
    /// `Latest<T>`.
    Latest,
    /// `Pwm`.
    Pwm,
    /// `Saturating<P>`.
    Saturating,
    /// `shared T`.
    Shared,
    /// A claimed serial port, before `.split()`.
    Uart,
    /// The transmit half of a serial port.
    Tx,
}

impl Recv {
    /// The receiver type of a task parameter, if it has operations.
    #[must_use]
    pub fn of_param(ty: &ParamTy) -> Option<Recv> {
        Some(match ty {
            ParamTy::Output => Recv::PinOutput,
            ParamTy::Input => Recv::PinInput,
            ParamTy::Sensor(_) => Recv::Sensor,
            ParamTy::Latest(_) => Recv::Latest,
            ParamTy::Pwm => Recv::Pwm,
            ParamTy::Saturating(_) => Recv::Saturating,
            ParamTy::Shared(_) => Recv::Shared,
            ParamTy::ResetCause => return None,
        })
    }
}

/// The header of one operation.
#[derive(Debug, PartialEq, Eq)]
pub struct OpHeader {
    /// The type the method is called on.
    pub recv: Recv,
    /// The method word.
    pub name: &'static str,
    /// The types of the arguments, in order.
    pub args: &'static [&'static str],
    /// The type of the result; `void` for none.
    pub result: &'static str,
    /// The states of the receiver in which the call is allowed.
    pub states: &'static [&'static str],
    /// Whether the call suspends the task (the mark `waits`, 15.1).
    pub waits: bool,
}

const fn op(
    recv: Recv,
    name: &'static str,
    args: &'static [&'static str],
    result: &'static str,
    states: &'static [&'static str],
    waits: bool,
) -> OpHeader {
    OpHeader {
        recv,
        name,
        args,
        result,
        states,
        waits,
    }
}

const LIVE: &[&str] = &["live"];

/// Every operation of `std` that a body may call on a handle.
pub static STD_OPS: &[OpHeader] = &[
    op(Recv::PinOutput, "set", &["bool"], "void", LIVE, false),
    op(Recv::PinInput, "pressed", &[], "bool", LIVE, false),
    op(Recv::Sensor, "read", &[], "?Q", LIVE, true),
    op(Recv::Shared, "read", &[], "T", LIVE, false),
    op(Recv::Latest, "get", &[], "?T", LIVE, false),
    op(Recv::Pwm, "duty", &["duty"], "void", LIVE, false),
    op(Recv::Saturating, "duty", &["duty"], "void", LIVE, false),
    op(Recv::Uart, "split", &[], "(Tx, Rx)", &["whole"], false),
    op(Recv::Tx, "print", &["format"], "void", LIVE, true),
];

/// The row of `name` on `recv`.
#[must_use]
pub fn find(recv: Recv, name: &str) -> Option<&'static OpHeader> {
    STD_OPS.iter().find(|o| o.recv == recv && o.name == name)
}

/// The rows of a receiver type.
pub fn rows_of(recv: Recv) -> impl Iterator<Item = &'static OpHeader> {
    STD_OPS.iter().filter(move |o| o.recv == recv)
}

/// Whether some receiver type has a method `name`.
#[must_use]
pub fn is_method(name: &str) -> bool {
    STD_OPS.iter().any(|o| o.name == name)
}

/// The row of `name` on the parameter type `ty`.
#[must_use]
pub fn find_on(ty: &ParamTy, name: &str) -> Option<&'static OpHeader> {
    find(Recv::of_param(ty)?, name)
}
