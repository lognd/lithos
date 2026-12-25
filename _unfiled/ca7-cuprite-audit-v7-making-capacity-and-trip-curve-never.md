+++
id = "01MA5CF027XWQK52VYJ416RXV1"
title = "CA7 cuprite audit V7: making capacity and trip curve never skipped; cases"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-18T20:10:59Z"
updated = "2026-12-25T06:45:32Z"
labels = ["creates:conformance/cuprite/C53401_interrupting_rating__*/**", "creates:conformance/cuprite/C53404_coordination_overlap__*/**"]
scope = ["docs/spec/cuprite/7_9_facility_power.md", "changelog.d/*", "conformance/cuprite/C53401_interrupting_rating__*/**", "conformance/cuprite/C53404_coordination_overlap__*/**"]

[[acceptance]]
text = "7_9 making-capacity and trip-curve rows state unproved missing_fact, never skipped (N14-C190)"
bound = true

[[acceptance]]
text = "four cases added (making, making_ok, ip_unavailable, curve_missing) with expect.toml and cards"
bound = true

[[acceptance]]
text = "spec gates and grammar gate pass, new_fail=0"
bound = true
+++
