Status: current; stub (an unproved outcome has no refuse side; the unit twin is cuprite-board tests/ground_reference.rs)

Rule: E12 (7.5, decision N14-L903, superseding the part_two_grounds refusal of N14-L508): a part whose own grounds sit in two unbonded refs and that states no `v_ref` is not refused on its nets; each member pin of it leaves E12 unproved.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: fx_iso;
  part b: fx_in_g;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u5.gnd1, b.gnd }
  ref gnd_iso: ground { j2.gnd, u5.gnd2 }
  rail v3v3 from j1.vin { u5.vdd1, b.vdd }
  rail v5_iso from j2.vin { u5.vdd2 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_5v_iso: Probe { net: v5_iso, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_gnd_iso: Probe { net: gnd_iso, class: .pogo, side: .bottom }
  net n: push_pull { u5.a, b.i }
  unused { u5.b }: nc;
}
```

Expected: `cup check` compiles; E12 is `unproved: missing_fact u5.a.v_ref` (and `u5.b.v_ref`); no bond is offered as a fix, a bond at an isolating part defeats the isolation. Stating `v_ref: gnd1` on the pin row of `a` and `v_ref: gnd2` on `b` proves it (`C51201_ground_reference__isolator_accept`).
