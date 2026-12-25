+++
id = "01M9P92BGFW6G2KG0564WFE9R6"
title = "Spec edits: 89FYZG0 follow-ups, quartzite pulls and qz flash debug kinds, galena iCE40 kit, with corpus cases"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-12T23:23:03Z"
updated = "2026-12-25T06:34:14Z"
labels = ["creates:conformance/lithos/M00127_flash_port_unsupported/**", "creates:docs/spec_review/4WFE9R6/**"]
scope = ["docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/galena/**", "docs/spec/quartzite/**", "docs/spec/lithos/10_tools/**", "docs/spec/lithos/04_regolith/4_11_diagnostic_registry.md", "docs/spec/lithos/registry/RENUMBER.md", "docs/spec/GLOSSARY.md", "docs/spec/lithos/01_overview/1_5_words_met_early.md", "conformance/galena/**", "conformance/quartzite/**", "changelog.d/**", "crates/regolith/regolith-diag/tests/registry.rs", "conformance/lithos/M00127_flash_port_unsupported/**", "docs/spec_review/4WFE9R6/**"]

[[acceptance]]
text = "tools/gates.py passes on the worktree spec and conformance (every gate rc=0 or at its baseline)"
bound = true

[[acceptance]]
text = "regolith-diag tests pass"
bound = true

[[acceptance]]
text = "ROWS.md lists the decision and code rows applied"
bound = true
+++
