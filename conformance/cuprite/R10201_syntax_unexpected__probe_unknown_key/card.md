Status: current; stub (reader tests `an_unknown_probe_key_is_r10201`, `an_unknown_side_is_r10201` and `an_unknown_class_is_r10201` in crates/cuprite/cuprite-board/tests/e15.rs)

Rule: a `Probe` takes the keys `net`, `class`, `side`, `pitch`, `bandwidth` and `inject`; `side` is `.top` or `.bottom`, `class` is `.pogo` or `.pad` (7.3, decision N14-L906). Any other key or word is `R10201 syntax_unexpected`.

Refused, `R10201 syntax_unexpected`: `testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom, colour: red }` (src/board.cup)

Fix: delete `colour: red`.
