Status: current

Rule: E5 with a `ramping` rail (7.10, 7.3, decision N14-C91): a ramping rail is one affine source shared by its members and by every limit that tracks it, so a pull-up to the receiver's own rail stays inside `V(vdd) + 0.3V` while that rail ramps (accept); pulled up to an independent rail `vb`, the input sits at 3.4 V while `va` ramps from 0 V (refuse).

Refused, `C50501 pin_voltage`: `net sig: analog { r1.p2, u1.i }` (src/board.cup)

Fix: `rail va from j1.vin { u1.vdd, r1.p1 }` and `rail vb from j2.vin { u3.vdd }` (src/board.cup)
