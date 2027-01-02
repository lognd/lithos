Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.3 Pulls presence, 7.5 E3): a net whose pull-path rail is not `on` at every case point of a declared `power_mode` is `unproved: pull_case_axis`. Here `v_aux` from `fx_reg_states` is `off` in `power_mode sleep`.

New fixture facets (`fx_os`, `fx_in_leak`, `fx_in_pd_reset`, `fx_reg_states`) arrive with the fixture ticket of the pull path ruling; until then the case is a stub.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od;
  part c: fx_in;
  part u1: fx_reg_states;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  power_mode sleep;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d.gnd, c.gnd, u1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { d.vdd, c.vdd, u1.in }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  rail v_aux from u1.out { r_p1.p1 }
  net n: open_drain { d.o, c.i, r_p1.p2 }
}
```

Expected: compiles; `cup check` prints `erc:E3 unproved` naming `pull_case_axis`, and the `not checked` line contains `pull_case_axis` once; `--deny-unchecked` refuses.
