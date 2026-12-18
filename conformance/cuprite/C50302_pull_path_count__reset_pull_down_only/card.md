Status: current; red until the pull path code lands (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: Pull rule (cuprite 7.3 Pulls, 7.5 E3): a facet `reset: pull_down` of a member that states no function is a pull of down direction, so on a net released high it is no pull path.

New fixture facets (`fx_os`, `fx_in_leak`, `fx_in_pd_reset`, `fx_reg_states`) arrive with the fixture ticket of the pull path ruling; until then the case is a stub.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od;
  part p: fx_in_pd_reset;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d.gnd, p.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { p.vdd, d.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { d.o, p.i }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`. Accept: add `part r_p1` (4.7kohm +/- 1%) from `n` to `v3v3`.
