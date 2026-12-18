Status: current; red until T8 (E5, E6)

Rule: E5 and result completeness (decision N14-L594): while a `supply_event` clause of the board is a skipped name, E5 reports `unproved: supply_event not read` and never proved or `no subject`.

Board (src/board.cup):

```
board esc_a rev r1 {
  boundary { temp_amb: -20degC..=50degC source "product spec 4.2" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "events listed in supply_event"),
                               supply_event from tables.fx_events [load_dump_58v] }
  ref gnd: ground { vin.gnd, c_bus.p2 }
  rail vbus from vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

Expected: `cup check` prints `erc:E5 unproved` naming `supply_event` while the front skips the clause; once T8 parses `supply_event` the case turns into a proof or a refusal and this expectation is replaced by it.
