Status: current; red until T6 (E2)

Rule: E2 (decision N14-L597): a connector net that has a pull in `firmware_absent` does not float when unmated, so no `unmated_float` name is written for it.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part l: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  connector j3: fx_hdr3 { side: .top }
  unused { j3.1, j3.3 }: nc;
  rail v3v3 from j1.vin { u2.vdd, r_pu.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  part r_pu: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  net sig: push_pull { l.i, j3.2, r_pu.p2 }
}
```

Expected: compiles; the `not checked` line has no `unmated_float:j3`.
