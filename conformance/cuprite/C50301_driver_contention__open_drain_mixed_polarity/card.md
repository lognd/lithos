Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.3 net, 7.5 E3): drivers of both polarities on one `open_drain` net (one that only pulls low, one that only pulls high) are driver contention, since both enabled short the rail through two switches.

New fixture facets (`fx_os`, `fx_in_leak`, `fx_in_pd_reset`, `fx_reg_states`) arrive with the fixture ticket of the pull path ruling; until then the case is a stub.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_od;
  part d2: fx_os;
  part c: fx_in_leak;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d1.gnd, d2.gnd, c.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { d1.vdd, d2.vdd, c.vdd, r_p1.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { d1.o, d2.o, c.i, r_p1.p2 }
}
```

Expected: exactly one `C50301 driver_contention` at the second driver member `d2.o`. Accept: `d2` removed.
