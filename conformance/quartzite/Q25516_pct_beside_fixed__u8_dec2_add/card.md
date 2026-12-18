Q25516 pct_beside_fixed
pct<u8> added to fixed<u8, dec: 2>
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L572); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `p + f` (equal scale 10^-2).
Accept: `p + f.to(pct<u8>)`.
