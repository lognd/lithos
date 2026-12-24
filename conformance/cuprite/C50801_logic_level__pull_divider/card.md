Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.5 E8): at a case point with no enabled driver, a net held by pulls has the level of the inline solve of the present pulls loaded by the `i_leak` band of its members; it must lie in a receiver window. E8 is not built; the case waits for the E8 code ticket.

New fixture facets (`fx_os`, `fx_in_leak`, `fx_in_pd_reset`, `fx_reg_states`) arrive with the fixture ticket of the pull path ruling; until then the case is a stub.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part sw1: fx_sw2;
  part c: fx_in_leak;
  part r_u: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_d: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2, c.gnd, r_d.p1 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { c.vdd, r_u.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { sw1.p1, c.i, r_u.p2, r_d.p2 }
}
```

Expected: at the switch-open case the level is about 1.65 V, in no window: exactly one `C50801 logic_level`, note `pull_level`. Accept: `r_d` removed.
