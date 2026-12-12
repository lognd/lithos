Status: current

Rule: A row 2 must name a net bound both to an MCU pin and to a `role heartbeat` port of an RTL-PWM bridge module.

Refused, `C53811 heartbeat_net_unbound`: `net hb: push_pull { mcu.pb1 as gpio.out, fpga.b0_2, r_hb.p1 }` (src/board.cup)

Fix: `net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }` (src/board.cup)
