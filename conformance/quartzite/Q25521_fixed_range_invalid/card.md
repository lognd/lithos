Q25521 fixed_range_invalid
a ranged sq or uq target whose interval is empty, leaves the width's range or has a bound that is not a whole multiple of 2^-n
fix: write a non-empty interval inside the width, on the 2^-n step

Status: current. Stub: written before the check is built (the tools do not emit Q25521 yet; decision N14-L764); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Spelling: sources use `fixed<..>` until quartzite-front reads `sq`/`uq`; the ranged form is `sq<m, n, lo ..= hi>` (3.5).

Refuse: `sq<3, 12, 2.0 ..= 1.0>` (empty interval), `Q25521 fixed_range_invalid`.
Accept: `sq<3, 12, 1.0 ..= 2.0>`.
Variants to add: an interval past the width (`sq<3, 12, 0.0 ..= 9.0>`), a bound off the `2^-n` step (`0.0 ..= 0.0001`). Check order: `R10201`, then `R25223`, then `Q25521` (N14-L768).
