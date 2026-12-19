### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L778, N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: `*` of an `sq` or `uq` by a run-time integer is `Q25523 fixed_form_not_built` (it would need a sign-kind ruling); `*` by a compile-time constant integer is exact (interval times the constant, same scale) and `*` between `sq` is built. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, 12>, n: i16) -> fixed<i32, 12> { a * n }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:53`.

Fix (`accept/`): multiply by a constant (`a * 2`) or by an `sq` (`a * b`).

Scope (decisions N14-L778, N14-L784, N14-L788): `Q25523 fixed_form_not_built` is an operator or class pairing that does not exist for an `sq`, `uq` or decimal fixed; a pct form of the same pairing is `Q25517 pct_form_not_built` (the pct code is reported first).
- Built, never this code: `*` of an `sq`, `uq` or decimal by a compile-time constant integer (a literal or a typed `const`), exact; `/` by an exact constant; unary `+`, unary minus and `abs` of an `sq`.
- Refused here: `*` by a run-time integer; `+ - compare min max` of an `sq`, `uq` or decimal with a bare number or a typed integer (a typed store of the constant, or `.to`, is the fix); shifts, bitwise, `+% -% +| -| *|`, remainder; unary `+ - abs ~` of a decimal; the division words `/! .divmod .mul_div .trunc_div .rem` on an `sq` or `uq`, and any division word with an `sq`, `uq`, decimal, quantity or Band divisor; a decimal beside a quantity or Band; a decimal signed beside a decimal unsigned (`DECS` with `DECU`, named or intermediate); `.to` between a decimal and an integer; a non-constant bare place stored into an `sq`, `uq` or decimal; `.trap` and `.check` on an `sq` or `uq`; a ranged `sq` or `uq` operand.
- Not this code: a quotient, root, trig function or `.wrap`, `.trap`, `.check` on a decimal fixed or `pct`, and a decimal mantissa beyond 32 bits, are `Q25517 pct_form_not_built`; mixed scales `Q25505`; beside an `f32` `Q25502`; an `sq` with a `uq` `Q25519`; an `sq` with a `pct` `Q25516`.
