+++
id = "01M9PDS505PBZJ9WHDVAP08JPE"
title = "Spec edits: r2 vet+newbie audits, lithos ch1-3, 10, 11, 13, registry"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-13T00:45:24Z"
updated = "2026-12-25T06:34:54Z"
idempotency_key = "r2-lithos-audit-fix"
labels = ["creates:docs/spec_review/AP08JPE/**"]
scope = ["docs/spec/lithos/01_overview/**", "docs/spec/lithos/02_boundaries/**", "docs/spec/lithos/03_syntax/**", "docs/spec/lithos/10_tools/**", "docs/spec/lithos/13_compiler/**", "docs/spec/lithos/registry/**", "docs/spec/README.md", "docs/spec_review/AP08JPE/**", "docs/spec/lithos/11_testing/11_2_test_form.md", "docs/spec/lithos/11_testing/11_14_goldens.md", "docs/spec/lithos/11_testing/11_15_ci_gates.md", "docs/spec/lithos/11_testing/README.md", "docs/spec/lithos/11_testing/11_8_cli_surface.md", "docs/spec/lithos/11_testing/11_1_principles.md", "changelog.d/**", "tools/keywords_check.py", "tools/tests/test_keywords.py", "docs/README.md"]

[[acceptance]]
text = "Given the r2 vet_lithos and newbie_lithos audits, when each in-scope finding is verified and applied, deferred or marked needs-Logan, then every change has a row in the ticket ROWS.md and the spec gates hold the baseline"
bound = true
+++
