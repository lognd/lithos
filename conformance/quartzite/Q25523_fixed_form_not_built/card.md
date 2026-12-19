Q25523 fixed_form_not_built
an sq or uq operator form that is not built: a shift, bitwise, wrapping or saturating operator or remainder, or an sq or uq beside an integer, a Band or a quantity
fix: write .to(T) or an sq * sq form; refused until a ruling lands

Status: current. Stub: written before the check is built (the tools do not emit Q25523 yet; decision N14-L768); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Spelling: sources use `fixed<iN, f>` until quartzite-front reads `sq`/`uq` (N14-L768).

Scope (lenient reading, owner-pending): Q25523 applies to a bare `sq`/`uq` place only. A quantity with a fixed-type first slot beside an integer (`V<fixed<..>> * 2`) is a quantity operation and is not refused here; `examples/bldc_esc` and its copies depend on that.

Refuse: `a * 2` with `a: fixed<i16, 12>`, `Q25523 fixed_form_not_built`.
Accept: `a * b` with both `fixed<i16, 12>` (`*` between sq is built).
Variants to add (refused): shift, bitwise, `+%`, `+|`, `*|`, remainder, beside a `Band`, beside a quantity. Accepted: unary minus of an sq, `abs`, `min`, `max`, constant `/`. Negatives with other codes: mixed scales `Q25505`, beside `f32` `Q25502`, sq with uq `Q25519`, sq with pct `Q25516`.
