### C53306 net_tie_without_bond

Status: current

Rule: a `resistor` part with one pin in each of two references that is the `at` site of no `bond` (7.7, decision N14-C43) (cuprite 7.7). Layer: cuprite stage 5 (ERC and board publish).

Refusing source (`refuse/src/board.cup`):
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  power_mode run;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  part fb2: generic.resistor { r: 10ohm +/- 1% ~ norm(3sigma), size: 0402 }
  ref gnd: ground { j1.gnd, fb2.p1 }
  ref agnd: ground { fb2.p2 }
  rail v3v3 from j1.vin { }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_agnd: Probe { net: agnd, class: .pogo, side: .bottom }
}
```
Expected: `C53306 net_tie_without_bond` at `src/board.cup:6:8`.

Fix (`accept/`): write `bond gnd -> agnd at fb2;`.

Test:
```toml
schema = 1
code = "C53306"
slug = "net_tie_without_bond"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["fb2", "bond"]
witness = {}
[accept]
allow = []
```
