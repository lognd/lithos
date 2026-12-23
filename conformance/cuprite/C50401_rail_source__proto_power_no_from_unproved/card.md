Status: current; stub (reader tests in crates/cuprite/cuprite-board/tests/proto_power.rs)

Rule: E4 (7.5, 7.6, decision N14-L907): a project proto `power` role with no `from` is a missing fact, not a source and not a load.

Board (src/board.cup):

```
proto Stack {
  electrical {
    faces: [up, down],
    roles: { v5: { kind: power }, gnd: { kind: ground } },
  }
}
board t rev a {
  ..
  port j1: Power.dc.in { .. }
  port s: Stack.up { i: 0mA..=100mA, .. }
  rail v5 from j1.vin { s.v5, ld.vdd }
}
```

Expected: compiles; `cup check` prints `erc:E4 unproved: missing_fact s.v5.from`.
