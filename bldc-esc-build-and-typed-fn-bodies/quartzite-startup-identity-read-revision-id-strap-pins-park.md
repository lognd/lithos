+++
id = "01M9X6YY49R61W3P1K6RE99WPK"
title = "quartzite: startup identity read (revision id, strap pins, park)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T16:00:55Z"
updated = "2026-12-25T06:40:03Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/**", "examples/*/pkgs/lib.st/**", "examples/*/README.md", "conformance/quartzite/_fixtures/g4/**", "conformance/quartzite/_toolchain/e2e/**", "crates/quartzite/quartzite-rt/**", "Cargo.lock"]

[[acceptance]]
text = "A part facet states revision_id, silicon_rev and input_settle, the front reads them, and check over a facet without them is Q07119 fact_revision_id_missing"
bound = true

[[acceptance]]
text = "The boot reads the revision id and the strap pins and a mismatch parks, with the strap pins back in their reset mode"
bound = true

[[acceptance]]
text = "qz build of the ESC under startup.identity: check no longer stops at the identity read"
bound = true
+++
