Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decision N14-L560): a connector member plus one local resistor pull with a complete sink limit; the limit is computed, the name stays.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part c: fx_in;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  connector j3: fx_hdr3 { side: .top }
  unused { j3.1, j3.3 }: nc;
  rail v3v3 from j1.vin { r_p1.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i, r_p1.p2, j3.2 }
}
```

Expected: compiles; the `not checked` line contains `pull_path` and does not contain `pull_sink_limit`; the E3 row is `erc:E3 unproved` with `n.far_side_pull` (V01: never `checked` while `pull_path` is named).
