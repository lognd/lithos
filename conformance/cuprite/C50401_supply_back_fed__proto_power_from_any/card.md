Status: current; stub (reader tests in crates/cuprite/cuprite-board/tests/proto_power.rs)

Rule: E4 (7.5, 7.6, decision N14-L907): `from: any` is a source the rail's `from` does not name.

Board (src/board.cup):

```
proto Stack {
  electrical {
    faces: [up, down],
    roles: { v5: { kind: power, from: any }, gnd: { kind: ground } },
  }
}
board t rev a {
  ..
  port j1: Power.dc.in { .. }
  port s: Stack.up { i: 0mA..=100mA, .. }
  rail v5 from j1.vin { s.v5, ld.vdd }
}
```

Expected: refused, `C50401 supply_back_fed` naming `s.v5` (a regulator or supply and a `from: any` role on one rail with no arbitration).
