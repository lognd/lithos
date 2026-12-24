Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.5 E8): a member input that states no `i_leak` leaves the pull-held level row `unproved: missing_fact <part>.<pin>.i_leak`, never `proved`.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part sw1: fx_sw2;
  part c: fx_in;
  part r_u: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2, c.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { c.vdd, r_u.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { sw1.p1, c.i, r_u.p2 }
}
```

Expected: compiles; the report has E8 `unproved: missing_fact c.i.i_leak` for `n`, not `proved`.
