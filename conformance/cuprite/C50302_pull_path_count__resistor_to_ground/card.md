Status: current; full case (E3fix, refreshed for decision N14-L911: the resistor reads as a pull only to the reference the rest level names); the refuse and accept boards are under refuse/src and accept/src

Rule: E3 (decisions N14-L595, N14-L911): an open_drain net with low-pulling drivers rests high; a resistor counts as its pull only when its other pin is on a `rail`, a resistor to a ground is no pull.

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
  ref gnd: ground { j1.gnd, r_p1.p1 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i, r_p1.p2 }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`, the cause naming the resistor `r_p1` and its far end `gnd`.

Fix: move the resistor's far pin to a `rail`.
