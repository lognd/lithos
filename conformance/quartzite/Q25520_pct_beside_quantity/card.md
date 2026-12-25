Q25520 pct_beside_quantity
a pct value in one operation or store with a Band, a quantity, a ratio constant or a typed dimensionless band outside a ratio-literal position
fix: write the pct as a ratio literal (+/- 2%) or convert with .to

Status: current. Stub: written before the check is built (the tools do not emit Q25520 yet; decision N14-L761); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Refuse: `d + v` with `d: pct<u16>` and `v: V<fixed<i16, frac: 12>>` (a quantity), `Q25520 pct_beside_quantity`.
Accept: the `%` in a ratio position, `v +/- 2%`.
Variants to add: beside a `Band`, beside a ratio constant, beside a typed dimensionless band (refused); a quantity whose first slot is a fixed type is `Q25520`, never `Q25516` (refused); beside `f32` stays `Q25502`, beside a bare integer `Q25512` (negatives, other codes).
