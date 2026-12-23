R25223 fixed_width_over_64
sq<m,n> or uq<m,n> with m + n > 64; not waivable
fix: keep m + n at 64 or less

Status: current. Stub: written before the check is built (the tools do not emit R25223 yet; decision N14-L764)); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Refuse: `static s: sq<40, 30> = 0;` (m + n = 70), `R25223 fixed_width_over_64`.
Accept: `sq<34, 30>` (w = 64).
Variants to add: `uq` over 64; not waivable; ordering after `R10201`. Accepted edges: `sq<1, 0>`, `uq<0, 16>` (N14-L768).
