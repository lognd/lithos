# `R25505 overflow_path` -- div_min_minus_one

Status: current; red until the checker lands (stub: no fixture sources yet).

- Rule: `MIN / -1` overflows the type; it is refused unless the operand intervals exclude the pair (4.9, decision N14-L691).
- Sketch: `let q: i8 = a / b;   // a in -128..=127, b in -1..=1`
- Expected: `R25505 overflow_path`; the interval of `a` holds `MIN` and of `b` holds `-1`.
- Fix: narrow `b` to exclude `-1`, or widen the result type.
