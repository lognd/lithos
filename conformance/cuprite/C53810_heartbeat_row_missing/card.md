Status: current

Rule: When row 2 is due (RTL PWM and an MCU pin on the bridge module's heartbeat net) it must be authored.

Refused, `C53810 heartbeat_row_missing`: `net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }   // fpga_if.hb is the foc module's role heartbeat port; r_hb pulls it low` (src/board.cup)

Fix: `net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }` (src/board.cup); `require heartbeat: beats(board.hb, interval: <= 2.1ms, hold_off: >= 20ms) source "two d_hb plus jitter" proved_by quartzite:t.watchdog;` (src/board.cup)
