# case: conformance/cuprite/C53118_axis_malformed__not_a_state/
Status: current

Rule: State axes (7.4, decision N14-C108): a gang entry is a state of its part (or `<net>.level`), in one axis only, with one value per point, each a value of the facet state; `not_a_state` is the malformation this case writes.

Refused, `C53118 axis_malformed`: `j2.lvl: [closed, open]` (src/board.cup)

Fix: the accept source (src/board.cup)
