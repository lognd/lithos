+++
id = "01M9Z0VCAZ1FRMTYY2AHPY83VP"
title = "quartzite: identity board-only report line and Q07119 cases"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-16T08:52:36Z"
updated = "2026-12-25T06:41:12Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/**", "crates/quartzite/quartzite-front/**", "conformance/quartzite/Q07119*/**", "conformance/quartzite/Q07216*/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "docs/notes/**", "changelog.d/**", "conformance/quartzite/_fixtures/**"]

[[acceptance]]
text = "qz build reports 'identity: board only (revision id unreadable)' when startup.identity is check and the part facet states revision_id unreadable; no such line otherwise"
bound = true

[[acceptance]]
text = "Q07119 fact_revision_id_missing has two full conformance cases (revision id, input_settle) run by a qz test; the stub is gone"
bound = true

[[acceptance]]
text = "bldc_esc still passes cup check, qz check, qz build on a temp copy"
bound = true

[[acceptance]]
text = "otp and level identity sources, the retained cause record and the probe report stay open, named in KNOWN_GAPS"
bound = true
+++
