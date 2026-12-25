+++
id = "01M9TPVW22AJNJ9DM8SYDWBJZ7"
title = "Make the informational CI gates blocking once their findings are fixed"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-14T16:41:08Z"
updated = "2026-12-25T06:38:38Z"
scope = [".github/**"]
+++

Follow-up of ~9M5KN5P. Each CI step below is informational; make it blocking once its findings are gone.
- frob check: DOC007 and DOC002 on docs/spec_review/5E5KJS4/ROWS.md, PM007 (~1F6TDBN, ~F78BT2C), PM010.
- link check: 201 link targets in docs/spec/DECISIONS.md and docs/spec/cuprite/7_22_decision_index.md use backslashes, so they break on Linux and GitHub.
- corpus lint (conformance_lint unregistered_code) and grammar gate (new_fail 20).
