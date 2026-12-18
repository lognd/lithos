Status: current; red until T8 (E5, E6)

Rule: E5 (decision N14-L598): `derating: none;` is the ratio 1 for `derating.voltage` and `derating.current`; the `operating` limit is read unmultiplied.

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
  rail vbus from j1.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
}
```

Expected: compiles; the voltage across `c_bus` is compared with its rating times 1.
