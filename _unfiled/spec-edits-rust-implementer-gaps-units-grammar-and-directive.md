+++
id = "01M9PB69WAZ8DZZ0PMRB6AV8A5"
title = "Spec edits: Rust-implementer gaps (units, grammar @ and .., directive registry, flownet body kind, store and time interfaces, rng edge)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-13T00:00:10Z"
updated = "2026-12-25T06:34:26Z"
labels = ["creates:docs/spec_review/B6AV8A5/**"]
scope = ["docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/lithos/registry/units.tsv", "docs/spec/lithos/registry/keywords.tsv", "docs/spec/lithos/03_syntax/keywords.md", "docs/spec/lithos/03_syntax/grammar.ebnf.md", "docs/spec/lithos/03_syntax/3_2_lexical_grammar.md", "docs/spec/lithos/04_regolith/4_10_module_inventory.md", "docs/spec/lithos/04_regolith/4_11_diagnostic_registry.md", "docs/spec/lithos/10_tools/10_1_lithos_cli.md", "docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "crates/regolith/regolith-units/data/units.toml", "changelog.d/**", "docs/spec/lithos/04_regolith/4_3_units_dimensions_and_kinds.md", "docs/spec_review/B6AV8A5/**", "docs/spec/fluorite/cards/CARDS.md", "conformance/fluorite/F50304_mach_exceeds_incompressible/**", "conformance/fluorite/F50901_moist_air_pressure_missing/**", "crates/regolith/regolith-syntax/tests/semantic_hash.rs"]

[[acceptance]]
text = "spec gates pass on the worktree spec"
bound = true

[[acceptance]]
text = "regolith-units and regolith-syntax tests pass"
bound = true

[[acceptance]]
text = "ROWS.md lists the rows applied and the items left open"
bound = true
+++
