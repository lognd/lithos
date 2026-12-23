Status: current; stub (the board is accepted and `cup check` prints the row unproved; the reader tests are in crates/cuprite/cuprite-board/tests/e15.rs)

Rule: E15 (7.5, decision N14-L906): a testpoint with no `side` or no `class` is counted by no row. A rail or ground whose only probes lack one is `erc:E15: unproved: missing_fact tp_3v3.side` (or `.class`), not a refusal; one complete probe proves it.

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
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

Expected: compiles; `cup check` prints `erc:E15 unproved` and `--deny-unchecked` refuses.
