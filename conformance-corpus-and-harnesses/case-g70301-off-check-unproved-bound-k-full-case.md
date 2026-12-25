+++
id = "01MA5JAD6T9V83KNVBZ7QTVES2"
title = "Case G70301 off_check_unproved (bound_k) full case"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-18T21:53:18Z"
updated = "2026-12-25T06:46:18Z"
labels = ["conformance", "galena", "creates:conformance/galena/G70301_safe_off_unproved__off_check_unproved/**"]
scope = ["conformance/galena/G70301_safe_off_unproved__off_check_unproved/**"]

[[acceptance]]
text = "Case dir holds card.md, expect.toml (full), refuse/ and accept/ workspaces differing only in carries/carries.toml (off_check outcome unproved:bound_k vs proved), per 11.11 line 160 and N14-L644"
bound = true

[[acceptance]]
text = "Only registered codes cited; conformance_lint, codes_lint, codes_index, link_check, ascii_check, keywords_check, gates.py and grammar gate pass, new_fail=0"
bound = true

[[acceptance]]
text = "SatFace error-reversal vector reported as a gap: Rust test vector under the L601 code ticket, no conformance case form"
bound = true
+++
