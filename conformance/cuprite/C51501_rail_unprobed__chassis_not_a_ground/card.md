Status: current; red until T2 (E15)

Rule: E15 (decision N14-L599): `ref .. : chassis` and `: pe` are not grounds and need no probe; only every rail and every `ref .. : ground` is read.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  ref shield: chassis { }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
}
```

Expected: compiles with no `C51501` for `shield`. (The empty `chassis` ref is illustrative; T2 gives it a member and checks the syntax against 7.7.)
