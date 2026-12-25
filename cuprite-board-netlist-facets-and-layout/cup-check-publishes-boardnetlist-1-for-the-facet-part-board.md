+++
id = "01M9VD3YTR3PVX1VRXQ4GSFH81"
title = "cup check publishes BoardNetlist@1 for the facet-part board subset"
type = "task"
category = "done"
outcome = "done"
priority = "high"
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-14T23:10:02Z"
updated = "2026-12-25T06:39:02Z"
scope = ["crates/cuprite/**", "crates/lithos/lithos-io/**", "docs/spec/cuprite/7_12_netlist_demand_select.md", "examples/*/README.md", "Cargo.lock", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "given a board of the facet-part subset, when cup check runs, then it publishes BoardNetlist@1 under .lithos/run, and a board outside the subset is refused as not built without publishing"
bound = true
+++
