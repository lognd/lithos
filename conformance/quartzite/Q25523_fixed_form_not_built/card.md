Q25523 fixed_form_not_built
an sq or uq operator form that is not built: a shift, bitwise, wrapping or saturating operator or remainder, or an sq or uq beside a decimal fixed, a Band or a quantity, or + - compare min max with an integer, or * by a run-time integer
fix: write .to(T), a typed store of the constant, or an sq * sq form; * by a compile-time constant integer is exact and built

Status: current. Stub: written before the check is built (the tools do not emit Q25523 yet; decision N14-L768); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Spelling: sources use `fixed<iN, f>` until quartzite-front reads `sq`/`uq` (N14-L768).

Scope (decision N14-L778): `*` of an sq/uq, or of a quantity with an sq/uq slot, by a compile-time constant integer is exact and accepted (interval times the constant, same scale); `examples/bldc_esc` and its copies depend on that. `*` by a run-time integer is refused.

Refuse: `a * n` with `a: fixed<i16, 12>` and a run-time integer `n`, and `a + 2`, `Q25523 fixed_form_not_built`.
Accept: `a * b` with both `fixed<i16, 12>` (`*` between sq is built); `a * 2` (constant, interval `[2*lo, 2*hi]`).
Variants to add (refused): shift, bitwise, `+%`, `+|`, `*|`, remainder, beside a `Band`, beside a quantity, beside a decimal fixed (including equal `n = 0`, `k = 0`). Accepted: unary minus of an sq, `abs`, `min`, `max`, constant `/`. Negatives with other codes: mixed scales `Q25505`, beside `f32` `Q25502`, sq with uq `Q25519`, sq with pct `Q25516`.
