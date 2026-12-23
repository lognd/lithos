Status: current; stub (reader test `a_second_complete_probe_on_the_same_rail_proves_it` in crates/cuprite/cuprite-board/tests/e15.rs)

Rule: E15 (7.5, decision N14-L906): a second, complete probe on the same rail proves it; the incomplete one is counted by no row and raises nothing.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo }
  testpoint tp_3v3b: Probe { net: v3v3, class: .pad, side: .top }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

Expected: compiles with no E15 unproved row.
