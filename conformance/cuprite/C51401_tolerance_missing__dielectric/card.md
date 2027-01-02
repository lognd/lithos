Status: current

Rule: E14 and the generic class table (7.3, decision N14-C68): `dielectric` is one of a closed enum; `1812` is a size row; a `source` may follow a generic record.

Refused, `C51401 tolerance_missing`: `part c1: generic.capacitor { c: 100nF +/- 10%, v: 16V, dielectric: .x9z, size: 0402 }` (src/board.cup)

Fix: `part c1: generic.capacitor { c: 100nF +/- 10%, v: 16V, dielectric: .x5r, size: 0402 }` (src/board.cup); `part c2: generic.capacitor { c: 10uF +/- 10%, v: 50V, dielectric: .x7r, size: 1812 } source "BOM r3"` (src/board.cup); `unused { c1.p1, c1.p2, c2.p1, c2.p2 }: nc;` (src/board.cup)
