Status: current

Rule: Mate check (7.2): a pair's skew across its path stays inside its proto budget; fixture cable `fx_cable_1p` skews 30ps per metre, so 2m (+/- 5cm) gives up to 61.5ps against the 50ps budget and 1m (+/- 5cm) up to 31.5ps.

Refused, `C53205 length_skew`: `cable c1: fx_cable_1p { length: 2m +/- 5cm }` (src/link.cup)

Fix: `cable c1: fx_cable_1p { length: 1m +/- 5cm }` (src/link.cup)
