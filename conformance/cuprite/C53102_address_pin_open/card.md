Status: current

Rule: Proto rule (7.6): an `I2c.target` address is derived from the strap nets its facet names; a target whose address pins sit on no strap net has no address (fixture `fx_i2c_t2`: address pin `a0`).

Refused, `C53102 address_pin_open`: `unused { u3.sda, u3.scl, u3.a0 }: nc;` (src/board.cup)

Fix: `part r_addr: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }` (src/board.cup); `ref gnd: ground { r_addr.p2 }` (src/board.cup); `net u3_addr: strap { u3.a0, r_addr.p1 }` (src/board.cup); `testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }` (src/board.cup); `testpoint tp_a: Probe { net: u3_addr, class: .pad, side: .top }` (src/board.cup); `unused { u3.sda, u3.scl }: nc;` (src/board.cup)
