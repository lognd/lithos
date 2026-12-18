Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.5 E3 limits): for a net released low the sink limit mirrors, the sum over pull paths of `voh_min / r.lo` (ground at 0 V exactly) must not exceed each driver's `ioh`.

New fixture facets (`fx_os`, `fx_in_leak`, `fx_in_pd_reset`, `fx_reg_states`) arrive with the fixture ticket of the pull path ruling; until then the case is a stub.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_os;
  part c: fx_in_leak;
  part r_p1: generic.resistor { r: 1kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d.gnd, c.gnd, r_p1.p1 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { d.vdd, c.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i, r_p1.p2 }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`, the cause naming `ioh` (`fx_os`: `voh_min` 2.4V, `ioh` 1mA; 2.4V / 990ohm = 2.4242.. mA > 1 mA, exact). Accept: 10kohm (0.2424.. mA).
