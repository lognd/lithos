Status: current; red until CV2 (stub: the code is in the corpus CHECKED list, so a full case would fail the runner before the code lands; the board below is the case body)

Rule: E3 (decision N14-L561): a member whose part has no loaded facet is named `pull_part_unread`, not `pull_path`, and makes the netlist incomplete.

Board (src/board.cup):

```
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part c: fx_in;
  part x: fx_no_such_part;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i, x.1 }
}
```

Expected: compiles or fails on the unknown part as the loader does today (the `x` part is a placeholder for any part whose facet is not read: the implementing ticket picks the fixture); the `not checked` line contains `pull_part_unread` and not `pull_path`; the netlist is reported incomplete (7.5, complete netlist).
