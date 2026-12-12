Status: current

Rule: E20: every bench step that injects a stimulus names an injector that the `test_access` carry holds (a testpoint with `inject:`).

Refused, `C52001 injector_missing`: `fault i2c1.sda: stuck_low after 2 for 20ms;` (src/t.qz)

Fix: `testpoint inj_sda: Probe { net: sda1, class: .pad, side: .top, inject: [stuck_low] }` (src/board.cup)
