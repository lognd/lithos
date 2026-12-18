Q07010 reset_value_invalid
a register reset value of a fact file that is wider than the register, a second `=` on one row, or signed
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L570); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `= 0x1_0000` on a `u16` register, a second `=` on one row, `= -1`.
Accept: `= 0xFFFF`.
