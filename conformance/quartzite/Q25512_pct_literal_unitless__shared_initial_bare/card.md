Q25512 pct_literal_unitless
a bare number as a shared pct initial value
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L585); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a shared object field `pct<u16>` with the initial value `37`. Accept: `37%`; a run-time test that the first read returns the initial mantissa (3750 for `37.5%`), not 37.
