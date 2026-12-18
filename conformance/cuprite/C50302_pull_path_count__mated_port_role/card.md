Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decision N14-L560): the same with a port role as the member instead of a connector position.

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
  port uart: Uart.dte on fx_hdr3.receptacle(3) { transient: none(because: "bench supply, case fixture"), pins { txd: 1, rxd: 2, gnd: 3 } }
  unused { uart.rxd, uart.gnd }: nc;
  net n: open_drain { d.o, c.i, uart.txd }
}
```

Expected: compiles; the `not checked` line contains `pull_path`; E3 `unproved` with `n.far_side_pull`. Unit twin: `pull_path_unread_member_is_named_not_refused` in tests/pull_path.rs.
