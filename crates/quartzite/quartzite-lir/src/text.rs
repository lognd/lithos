//! The canonical `LIR@1` text (29.5.7 Grammar, Canonical text; LV10).

use crate::unit::LirUnit;
use crate::verify::Refusal;

/// Parse one canonical unit. No rule but LV10 is judged here.
///
/// # Errors
/// A [`Refusal`] naming `LV10` on any text that is not canonical (29.5.7).
pub fn parse_unit(text: &[u8]) -> Result<LirUnit, Refusal> {
    todo!("IC-LIR parse_unit")
}

/// Print a unit canonically; `print_unit(&parse_unit(t)?) == t` on every canonical `t`.
pub fn print_unit(unit: &LirUnit) -> Vec<u8> {
    todo!("IC-LIR print_unit")
}
