Status: current; full case (E3dir, decision N14-L911); the refuse and accept boards are under refuse/src and accept/src

Rule: E3 (decision N14-L911): an open_drain net rests high; a `reset: pull_down` pin is no pull for a low-pulling driver.

Board (src/board.cup, refuse side):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part p: fx_pd_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: open_drain { d.o, p.i }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`, the message containing `p.i`, ``n``.
