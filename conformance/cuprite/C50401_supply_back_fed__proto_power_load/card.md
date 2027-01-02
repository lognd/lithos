Status: current; stub (reader tests in crates/cuprite/cuprite-board/tests/proto_power.rs)

Rule: E4, 7.11 (7.6, decision N14-L907): a role whose `from` names the other face is a source; on the face `from` names it is a load.

Board (src/board.cup):

```
proto Stack {
  electrical {
    faces: [up, down],
    roles: { v5: { kind: power, from: down }, gnd: { kind: ground } },
  }
}
board t rev a {
  ..
  port j1: Power.dc.in { .. }
  port s: Stack.up { i: 0mA..=100mA, .. }
  rail v5 from j1.vin { s.v5, ld.vdd }
}
```

Expected: with `from: down` the `up` port is a source (refused, `C50401 supply_back_fed`); the mirrored `down` port is a load and compiles.
