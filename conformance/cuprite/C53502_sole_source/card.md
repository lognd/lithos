Status: current

Rule: Lifecycle (7.12): a part whose admitted members all come from one manufacturer is reported as `sole_source` (level `report`); the counted waiver `assumed(sole_source, ..)` accepts the risk.

Refused, `C53502 sole_source`: `rank by cost from vendor.lcsc@2026-10-01 explain;` (src/board.cup)

Fix: `rank by cost from vendor.lcsc@2026-10-01 explain` (src/board.cup); `assumed(sole_source, because: "single-source regulator accepted for the pilot lot", expires: "2027-06-30");` (src/board.cup)
