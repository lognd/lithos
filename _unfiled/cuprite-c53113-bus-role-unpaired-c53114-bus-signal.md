+++
id = "01M9XRFH4SMVWGZCK1NHAG151G"
title = "cuprite: C53113 bus_role_unpaired, C53114 bus_signal_redeclared, C53119 case_space_exceeds_cap full corpus cases"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-15T21:07:04Z"
updated = "2026-12-25T06:40:20Z"
scope = ["crates/cuprite/**", "conformance/cuprite/**", "docs/spec/cuprite/**"]

[[acceptance]]
text = "Every full C53113 and C53114 case passes both runs through compile_board"
bound = true

[[acceptance]]
text = "Every full C53119 case passes both runs through compile_board"
bound = true
+++
