Status: current

Rule: E16: every programmable net (reset, enable, strap, boot) and every bus net has a testpoint or the counted waiver `assumed(net_unreachable, ..)`; fixture `fx_rst_in.nreset` is a reset input.

Refused, `C51601 net_unreachable`: `net imu_nrst: push_pull { u2.o, u3.nreset }` (src/board.cup)

Fix: `testpoint tp_nrst: Probe { net: imu_nrst, class: .pad, side: .top }` (src/board.cup)
