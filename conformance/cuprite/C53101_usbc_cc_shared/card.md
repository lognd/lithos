Status: current

Rule: Proto rule (7.6): the shipped `Usb.C.sink` proto needs one `Rd` per CC pin; two CC pins sharing one pull-down is not a sink.

Refused, `C53101 usbc_cc_shared`: `part r_rd: generic.resistor { r: 5.1kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup); `ref gnd: ground { usb.gnd, r_rd.p2, u2.gnd }` (src/board.cup); `net cc: analog { usb.cc1, usb.cc2, r_rd.p1 }` (src/board.cup)

Fix: `part r_rd1: generic.resistor { r: 5.1kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup); `part r_rd2: generic.resistor { r: 5.1kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup); `ref gnd: ground { usb.gnd, r_rd1.p2, r_rd2.p2, u2.gnd }` (src/board.cup); `net cc1: analog { usb.cc1, r_rd1.p1 }` (src/board.cup); `net cc2: analog { usb.cc2, r_rd2.p1 }` (src/board.cup)
