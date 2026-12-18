Status: current; red until T6 (E2)

Rule: E2 (decision N14-L593): a pin that is both an input and a driver is a driver of its net only through a separate member; a sole bidirectional pin is not its own driver. Needs a fixture facet `fx_bidir` (a pin `io` with `input: true` and `drive: tri_state`) in `_fixtures/pkgs/lib.fx`, which T6 adds; until then the case is a stub.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part b: fx_bidir;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net n: push_pull { b.io }
}
```

Expected: exactly one `C50201 undriven_input` at `n`, mode `run`; the case becomes a full refuse/accept pair when `fx_bidir` exists (accept: a second member that drives).
