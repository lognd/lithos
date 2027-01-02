Status: current

Rule: Address straps (7.6, decision N14-C67): an address pin is held by a `strap` net or by membership of a rail or ground; one on a net an output drives has no derived address.

Refused, `C53102 address_pin_open`: `part u3: fx_i2c_t2;` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, u3.a0 }` (src/board.cup); `unused { d.o }: nc;` (src/board.cup)
