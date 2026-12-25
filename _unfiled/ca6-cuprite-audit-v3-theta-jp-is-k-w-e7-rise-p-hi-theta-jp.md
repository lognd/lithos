+++
id = "01MA5C6QSE3FCY77VPCTYZJ5R6"
title = "CA6 cuprite audit V3: theta_jp is K/W, E7 rise P.hi * theta_jp.hi"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-18T20:06:29Z"
updated = "2026-12-25T06:45:29Z"
labels = ["creates:conformance/cuprite/C53122_facet_unit_missing__theta_wrong_unit/**"]
scope = ["docs/spec/cuprite/7_5_erc_obligations.md", "conformance/cuprite/_fixtures/pkgs/**", "changelog.d/*", "conformance/cuprite/C50701_dissipation/**", "conformance/cuprite/C53122_facet_unit_missing/**", "conformance/cuprite/C53122_facet_unit_missing__theta_wrong_unit/**"]

[[acceptance]]
text = "7_5 E7 rows (C50701, C50702) use P.hi * theta_jp.hi, theta_jp is K/W, no g_jp reciprocal"
bound = true

[[acceptance]]
text = "C50701 card and fixtures use theta_jp 20[K/W]; case C50701_dissipation__theta_wrong_unit refuses C53122 facet_unit_missing (wrong_dimension)"
bound = true

[[acceptance]]
text = "spec gates and grammar gate pass, new_fail=0"
bound = true
+++
