# `R25414 operand_outside_domain` -- float_div_may_nan

Status: current; red until the checker lands (stub: no fixture sources yet).

- Rule: NaN, infinities and a signed zero are never kernel values; a target step that can produce one is refused (4.2, decision N14-L689).
- Sketch: `let r = x / y;   // y's interval holds 0`
- Expected: `R25414 operand_outside_domain`; the divisor interval reaches zero, so the step can produce NaN or an infinity.
- Fix: constrain `y` away from zero.
