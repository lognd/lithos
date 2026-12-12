Status: current

Rule: Proto rule (7.6): every external port of a board or system declares a transient (`surge`, `esd` or `transient: none(because: "..")`); a `todo` stub board is exempt.

Refused, `C53104 transient_undeclared`: `port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA }` (src/board.cup)

Fix: `port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, surge: { level: 6Vdc, duration: 1ms, z_src: 100mohm } source "cell lead hot-plug, pack ICD r1" }` (src/board.cup)
