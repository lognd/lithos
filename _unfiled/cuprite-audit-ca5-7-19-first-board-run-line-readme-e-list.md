+++
id = "01MA5BWSF4ZPV53PKAV8DTG70C"
title = "cuprite audit CA5: 7.19 First board run line, README E-list, C53110 variant cases"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-18T20:01:03Z"
updated = "2026-12-25T06:45:25Z"
labels = ["creates:conformance/cuprite/C53110_**"]
scope = ["docs/spec/cuprite/7_19_complete_example.md", "docs/spec/cuprite/README.md", "conformance/cuprite/C53110_*/**", "changelog.d/*", "conformance/cuprite/C53110_**"]

[[acceptance]]
text = "7.19 First board states the run command (form of 1.7) and README E-list names the rows the table prints"
bound = true

[[acceptance]]
text = "C53110 variant cases no_derating, no_layout, no_power_mode, all_present_accept exist; base card names boundary; grammar gate new_fail=0"
bound = true

[[acceptance]]
text = "spec gates (codes_lint, codes_index, link, ascii, keywords, conformance_lint, gates.py) pass as before"
bound = true
+++
