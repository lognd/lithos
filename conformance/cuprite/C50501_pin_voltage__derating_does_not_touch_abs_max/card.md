Status: current; red until T8 (E5, E6)

Rule: E5 (decision N14-L598): a policy pack ratio below 1 multiplies the `operating` rows and the `v`, `v_r` of two-terminal parts and never an `abs_max` row; a pin whose voltage lies between `operating * ratio` and `abs_max` is refused on the `operating` row only.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: lib.policy.fx_derate_90;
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

Expected: the `abs_max` row of every part is read at its stated value; the board is refused, if at all, on an `operating` row. Needs a policy pack fixture `lib.policy.fx_derate_90` with `derating.voltage = 9/10` that T8 adds.
