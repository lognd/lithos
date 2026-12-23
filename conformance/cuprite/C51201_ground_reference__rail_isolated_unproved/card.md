Status: current; stub (an unproved outcome has no refuse side; the unit twin is cuprite-board tests/ground_reference.rs)

Rule: E12 (7.5, decision N14-L903, amending N14-L508 and N14-L596): E12 reads a rail. An isolating part with no `v_ref` whose supply pins `vdd1` and `vdd2` sit on two rails leaves `unproved: missing_fact u5.vdd1.v_ref` and `u5.vdd2.v_ref`, and the name `rail_ground_reference` is in the `not checked` line once; the name adds no subject and does not make the netlist incomplete.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: fx_iso;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u5.gnd1 }
  ref gnd_iso: ground { j2.gnd, u5.gnd2 }
  rail v3v3 from j1.vin { u5.vdd1 }
  rail v5_iso from j2.vin { u5.vdd2 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_5v_iso: Probe { net: v5_iso, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_gnd_iso: Probe { net: gnd_iso, class: .pogo, side: .bottom }
  net n: analog { u5.a, u5.b }
}
```

Expected: `cup check` compiles; E12 is unproved for `u5.vdd1.v_ref` and `u5.vdd2.v_ref`; the `not checked` line holds `rail_ground_reference` once; `--deny-unchecked=all` refuses it with `M00129 unchecked_denied`.
