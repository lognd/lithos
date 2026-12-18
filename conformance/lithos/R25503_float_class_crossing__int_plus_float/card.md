# `R25503 float_class_crossing` -- int_plus_float

Status: current; red until the checker lands (stub: no fixture sources yet).

- Rule: No operand is coerced to another class; an integer plus a float has no operator entry (4.5, decision N14-L690).
- Sketch: `let y = n + f;   // n: i32, f: f32`
- Expected: `R25503 float_class_crossing`; a pair with no operator-table entry.
- Fix: convert one side explicitly.
