Q07010 reset_value_invalid
reset literal wider than the register
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L570); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a `u16` register row with `= 0x1_0000`.
Accept: the same row with `= 0xFFFF`.
