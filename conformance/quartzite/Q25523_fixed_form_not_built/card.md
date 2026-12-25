### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L778, N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: `*` of a binary fixed by a run-time integer is `Q25523 fixed_form_not_built` (it would need a sign-kind ruling); `*` by a compile-time constant integer is exact (interval times the constant, same scale) and `*` between signed fixed is built. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 12>, n: i16) -> fixed<i32, frac: 12> { a * n }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:65`.

Fix (`accept/`): multiply by a constant (`a * 2`) or by a signed fixed (`a * b`).

Scope (decisions N14-L778, N14-L784, N14-L788): `Q25523 fixed_form_not_built` is an operator or class pairing that does not exist for a binary fixed or decimal fixed; a pct form of the same pairing is `Q25517 pct_form_not_built` (the pct code is reported first).
- Built, never this code: `*` of a binary fixed or decimal by a compile-time constant integer (a literal or a typed `const`), exact; `/` by an exact constant; unary `+`, unary minus and `abs` of a signed fixed.
- Refused here: `*` by a run-time integer; `+ - compare min max` of a binary fixed or decimal with a bare number or a typed integer (a typed store of the constant, or `.to`, is the fix); shifts, bitwise, `+% -% +| -| *|`, remainder; unary `+ - abs ~` of a decimal; the division words `/! .divmod .mul_div .trunc_div .rem` on a binary fixed, and any division word with a binary fixed, decimal, quantity or Band divisor; a decimal beside a quantity or Band; a decimal signed beside a decimal unsigned (`DECS` with `DECU`, named or intermediate); `.to` between a decimal and an integer; a non-constant bare place stored into a binary fixed or decimal; `.trap` and `.check` on a binary fixed; a ranged binary fixed operand.
- Not this code: a quotient, root, trig function or `.wrap`, `.trap`, `.check` on a decimal fixed or `pct`, and a decimal mantissa beyond 32 bits, are `Q25517 pct_form_not_built`; mixed scales `Q25505`; beside an `f32` `Q25502`; a signed fixed with an unsigned fixed `Q25519`; a signed fixed with a `pct` `Q25516`.
