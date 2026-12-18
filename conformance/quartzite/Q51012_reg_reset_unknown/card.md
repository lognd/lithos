Q51012 reg_reset_unknown
`..reset` on a register whose fact file states no reset value
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L570); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `reg.write(en: true, ..reset)` on a fixture register row with no `=`.
Accept: the row states `= 0x0500`; the stores carry the other fields' reset bits.
