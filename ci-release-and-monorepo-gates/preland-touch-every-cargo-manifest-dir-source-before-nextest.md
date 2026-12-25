+++
id = "01MA75Q20C49NMZVGDBANXHQWB"
title = "preland: touch every CARGO_MANIFEST_DIR source before nextest"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-19T12:51:32Z"
updated = "2026-12-25T06:47:46Z"
scope = ["tools"]

[[acceptance]]
text = "preland s_nextest touches every tests/*.rs and src/*.rs containing CARGO_MANIFEST_DIR; tool test passes"
bound = true
+++
