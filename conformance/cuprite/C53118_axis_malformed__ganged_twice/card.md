# case: conformance/cuprite/C53118_axis_malformed__ganged_twice/
Status: current

Rule: State axes (7.4, decision N14-C108): a gang entry is a state of its part (or `<net>.level`), in one axis only, with one value per point, each a value of the facet state; `ganged_twice` is the malformation this case writes.

Refused, `C53118 axis_malformed`: `axis other: [x, y] {
    j1.pos: [open, closed]
  }` (src/board.cup)

Fix: the accept source (src/board.cup)
