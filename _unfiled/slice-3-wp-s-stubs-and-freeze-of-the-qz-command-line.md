+++
id = "01M9R2003NKHAEKSPVXT0WE2WP"
title = "Slice 3 WP-S: stubs and freeze of the qz command line interfaces, IC block, IC-QZ bump F5"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-13T15:57:55Z"
updated = "2026-12-25T06:38:04Z"
scope = ["crates/lithos/magnetite/**", "crates/lithos/lithos-io/**", "crates/quartzite/qz/src/**", "crates/quartzite/qz/Cargo.toml", "crates/quartzite/qz/tests/freeze.rs", "crates/quartzite/quartzite-front/src/**", "crates/quartzite/quartzite-mid/src/**", "Cargo.*", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "docs/spec/DECISIONS.md", "changelog.d/**"]

[[acceptance]]
text = "Given the signatures of slice3_plan section 5 as amended by N14-L419, when the workspace builds, then every one exists as a todo!() stub and tests/freeze.rs of magnetite, lithos-io and qz compile and pass"
bound = true

[[acceptance]]
text = "Given the F5 bump, when quartzite-front and quartzite-mid build and test, then Unsupported carries form and at: Option<Span> and every caller is fixed"
bound = true

[[acceptance]]
text = "Given the IC block, when 14.4 and DECISIONS.md are read, then the slice 3 additions are frozen with a numbered row and layer_lint and write_lint pass"
bound = true
+++

WP-S of docs/notes/slice3_plan.md section 8.
