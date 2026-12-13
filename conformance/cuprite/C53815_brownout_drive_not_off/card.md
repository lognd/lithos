Status: current

Rule: Supply events (7.4): while `v <= uvlo.fall.lo` in an event, every bridge drive net is at its `off:` level (the safe-load state of 7.3); a gate-driver input held only by an MCU pin is not off when the MCU browns out.

Refused, `C53815 brownout_drive_not_off`: `net inha: push_pull { mcu.pa8, drv.inha }` (src/board.cup)

Fix: `part r_inha: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }` (src/board.cup); `net inha: push_pull { mcu.pa8, drv.inha, r_inha.p1 }` (src/board.cup); `ref gnd: ground { r_inha.p2 }` (src/board.cup); `testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }` (src/board.cup)
