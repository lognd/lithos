+++
id = "01MA5P267JKC0PA7M5W6TVZ39A"
title = "conformance stanza: accept verb derive --relock (M00101 phys_changed case)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-18T22:58:46Z"
updated = "2026-12-25T06:46:28Z"
scope = ["crates/lithos/lithos-conformance/src/stanza.rs", "conformance/lithos/M00101_lock_mismatch__phys_changed/**", "crates/lithos/lithos-conformance/tests/**", "changelog.d/**"]

[[acceptance]]
text = "nextest corpus every_case_stanza_parses_and_lints passes"
bound = true

[[acceptance]]
text = "pre-land spec gates and whole-package nextest of lithos-conformance pass"
bound = true
+++
