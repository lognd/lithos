+++
id = "01M9XCA7PJMK1W3MCJ2VREQ28E"
title = "spec: decision row for IC-OBJ park field (BootPlan, StartupSpec)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-15T17:34:28Z"
updated = "2026-12-15T17:47:32Z"
scope = ["docs/spec/DECISIONS.md", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "crates/quartzite/quartzite-rt/tests/**"]

[[acceptance]]
text = "DECISIONS carries a row for the additive IC-OBJ field park on BootPlan and StartupSpec and 14.4 shows it"
bound = true

[[acceptance]]
text = "A freeze test names StartupSpec.park as Option<Symbol>"
bound = true
+++
