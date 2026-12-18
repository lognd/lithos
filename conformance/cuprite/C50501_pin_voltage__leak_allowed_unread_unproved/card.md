Status: current; red until T8 (E5, E6)

Rule: E5 and result completeness (decision N14-L594): a `leak_allowed` clause that is a skipped name leaves the back-power half of E5 `unproved: leak_allowed not read`.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j1: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, c_bus.p2 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail vbus from j1.vin { c_bus.p1 } leak_allowed 1mA
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
}
```

Expected: `erc:E5 unproved` naming `leak_allowed` while the front skips the clause. (The rail clause spelling is the one 7.3 gives for `leak_allowed`; T8 checks it.)
