Q25516 pct_beside_fixed
`pct<uN>` and a `fixed` value in one operation or store with no `.to`
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L572); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `p + f` with `p: pct<u8>`, `f: fixed<u8, dec: 2>`.
Accept: `p + f.to(pct<u8>)`.
