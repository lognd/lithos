R25420 nominal_on_exact_value
a .nominal of a value with no tolerance sources (a typed fixed of any kind, a pct, an integer); refused, never the identity
fix: take .nominal only of a value that carries a tolerance

Status: current. Stub: written before the check is built (the tools do not emit R25420 yet; decision N14-L765)); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Refuse: `a.nominal` with `a: fixed<i16, frac: 12>`, `R25420 nominal_on_exact_value`.
Accept: `(v +/- 1%).nominal` on a toleranced quantity.
Variants to add (refused): `.nominal` of a `pct`, of an integer, of an unsigned fixed, of a `fixed` place.
