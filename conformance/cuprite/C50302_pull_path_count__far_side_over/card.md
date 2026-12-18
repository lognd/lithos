Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decision N14-L595): the local pulls alone exceed the driver's `iol` at its `vol_max`; mated pulls only add current, so the refusal is real although `pull_path` is named.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part c: fx_in;
  part r_p1: generic.resistor { r: 1kohm +/- 0%, size: 0402 }
  part r_p2: generic.resistor { r: 1kohm +/- 0%, size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  connector j3: fx_hdr3 { side: .top }
  rail v3v3 from j1.vin { r_p1.p1, r_p2.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  unused { j3.1, j3.3 }: nc;
  net n: open_drain { d.o, c.i, r_p1.p2, r_p2.p2, j3.2 }
}
```

Expected: exactly one `C50302 pull_path_count` at the net `n` (the sink limit named, 6 mA against `iol` 3 mA); the `not checked` line still contains `pull_path`.
