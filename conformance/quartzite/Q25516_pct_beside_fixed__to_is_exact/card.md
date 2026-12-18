Q25516 pct_beside_fixed
the `.to` between pct and an equal-scale fixed is exact
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L572); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Accept: `.to(pct<u8>)` of a `fixed<u8, dec: 2>` with no rounding word; no `R25009`.
