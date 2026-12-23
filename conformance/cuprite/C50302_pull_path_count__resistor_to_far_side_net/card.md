Status: current; full case (E3dir, decision N14-L923 item 6); the refuse and accept boards are under refuse/src and accept/src

Rule: E3 (decision N14-L923, item 6): a resistor to a net that has a far-side member is no pull; the message prints the `port` and `rail` lines to declare.

Board (src/board.cup, refuse side):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part c: fx_in;
  part h: fx_hdr3;
  unused { h.2, h.3 }: nc;
  part c2: fx_in;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net m: push_pull { r_p1.p1, h.1, c2.i }
  net n: open_drain { d.o, c.i, r_p1.p2 }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`, the message containing `carries a supply`, `port <NAME>: <Proto> on h`, `rail m from <NAME>.<ROLE>`, ``n``.
