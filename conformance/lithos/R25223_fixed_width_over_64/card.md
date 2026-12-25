R25223 fixed_width_over_64
a fixed<.., frac: n> whose first argument is wider than 64 bits; not waivable
fix: keep the stored integer at 64 bits or less

Status: current. Stub: written before the check is built (the tools do not emit R25223 yet; decision N14-L764)); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Refuse: `static s: fixed<i70, frac: 30> = 0;` (70 bits), `R25223 fixed_width_over_64`.
Accept: `fixed<i64, frac: 30>` (64 bits).
Variants to add: unsigned fixed over 64; not waivable; ordering after `R10201`. Accepted edges: `fixed<i1, frac: 0>`, `fixed<u16, frac: 16>` (N14-L768).
