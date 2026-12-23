Status: current; full case (E3dir, decision N14-L911); the refuse and accept boards are under refuse/src and accept/src

Rule: E3 (decision N14-L911): an `open_source` driver rests low; a resistor to a rail is no pull, a resistor to a ground is.

Board (src/board.cup, refuse side):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_os;
  part c: fx_in;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_p1.p1 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i, r_p1.p2 }
}
```

Expected: exactly one `C50302 pull_path_count` at `n`, the message containing `r_p1`, `v3v3`, `rests low`, ``n``.
