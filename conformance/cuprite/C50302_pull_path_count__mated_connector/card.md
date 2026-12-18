Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decision N14-L560): an open-drain net with a member that is a position of a declared `connector` and no local pull is not refused; the pull is on the mated board.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part c: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  connector j3: fx_hdr3 { side: .top }
  unused { j3.1, j3.3 }: nc;
  net n: open_drain { d.o, c.i, j3.2 }
}
```

Expected: compiles; the `not checked` line contains `pull_path`; the E3 row is `erc:E3 unproved` with `n.far_side_pull`; `--deny-unchecked` refuses naming `pull_path`.
