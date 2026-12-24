# `R25214 wrap_ordered` -- lt

Status: current; red until the checker lands (stub: no fixture sources yet).

- Rule: `<` on a `wrap` value is refused; order on a wrap value is `before` / `after` (4.9, decision N14-L694).
- Sketch: `if a < b { .. }   // a, b: wrap<8>`
- Expected: `R25214 wrap_ordered`; an order comparison on a wrap value.
- Fix: use `before(a, b)`.
