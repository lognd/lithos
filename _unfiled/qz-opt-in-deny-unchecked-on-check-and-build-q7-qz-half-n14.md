+++
id = "01MA381WP16H49AE9ZYQ3DRT65"
title = "qz: opt-in --deny-unchecked on check and build (Q7 qz half, N14-L502, M00129)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T00:15:27Z"
updated = "2026-12-25T06:43:16Z"
scope = ["crates/quartzite/qz/**", "docs/using_qz.md", "changelog.d/**", "conformance/lithos/M00129_unchecked_denied/**"]

[[links]]
kind = "blocked-by"
target = "01MA37SDENV8BRQKQNNVDQ9YHF"

[[acceptance]]
text = "qz check and qz build --deny-unchecked exit 1 with M00129 unchecked_denied when the claims line or the not-a-release-input list is non-empty; without the flag exits are unchanged (nextest)"
bound = true
+++

cup half landed in ~VDQ9YHF with code M00129 and decision N14-L502 (text already says qz). Hook: crates/quartzite/qz/src/cli.rs Args plus FLAGS; claims_line in claims.rs; report.rs unchecked list. qz --release is refused by M00113 and is not this flag; ci.yml does not use qz --release. Blocked on the lease of ~TMWV3KJ (qz/**).
