Status: current

Rule: Tier gate (7.21, decision Q153): a construct of a later tier than the compiler implements is refused at parse, never ignored; `pcb_intent` is v0.5 and the workspace pins cuprite v0.

Refused, `C10001 construct_outside_tier`: `pcb_intent {` (src/board.cup); `length_group g1 { nets: [n], max: 50mm }` (src/board.cup); `}` (src/board.cup)

Fix: delete the refused lines
