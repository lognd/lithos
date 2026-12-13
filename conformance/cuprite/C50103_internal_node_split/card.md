Status: current

Rule: E1 (7.3b `paths` `join` rows, which replace `internal_nodes`; decision N14-C89): the pins of one internal node of a package (the four drain pins of an SO-8 FET) are on one net; drain pin `d4` on `gnd` while `d1`..`d3` are on `sw` shorts the switch node to ground inside the part.

Refused, `C50103 internal_node_split`: `ref gnd: ground { j1.gnd, q1.s1, q1.s2, q1.s3, q1.d4 }` (src/board.cup)

Fix: move `q1.d4` from `gnd` to `sw` (src/board.cup)

Source: transcribed from cuprite cards/CARDS.md (ticket ~PK3D574, C-3); the directory was missing.
