Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decisions N14-L560, N14-L595): an open-drain net with a connector position member, one local resistor pull to a rail and the facets that make all three limits computable (`iol`, `parasitic`, a bus `rise_time_max`) compiles with no refusal; the result for the net is never proved.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  connector j3: fx_hdr3 { side: .top }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2, j3.2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  unused { j3.1, j3.3 }: nc;
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
}
```

Expected: `cup check` prints `erc:E3 unproved` naming `far_side_pull` (`sda1.far_side_pull`) and the `not checked` line contains `pull_path`; `--deny-unchecked` refuses with `M00129 unchecked_denied`; a sink-limit, rise-time or supply-budget pass is not printed as proved. Unit twin: cuprite-board tests/pull_path.rs.
