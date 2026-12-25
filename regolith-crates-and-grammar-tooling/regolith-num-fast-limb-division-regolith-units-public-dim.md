+++
id = "01M9PB6A9JGB6PSMH9BCD8NADN"
title = "regolith-num fast limb division; regolith-units public Dim mul/div (IC-UNITS)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-13T00:00:10Z"
updated = "2026-12-25T06:34:30Z"
scope = ["crates/regolith/regolith-num", "crates/regolith/regolith-units/src/**", "crates/regolith/regolith-units/tests/**"]

[[acceptance]]
text = "bigint division is limb-based long division, differential property tests vs old bit-serial implementation pass, all vectors pass, regolith-uncertain tests faster"
bound = true

[[acceptance]]
text = "Dim mul/div public per IC-UNITS with tests"
bound = true
+++
