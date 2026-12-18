Q25516 pct_beside_fixed
store of fixed<u16, dec: 4> into pct<u16>
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L572); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a store of a `fixed<u16, dec: 4>` value into a `pct<u16>` binding with no `.to`.
Accept: the store through `.to(pct<u16>)`.
