+++
id = "01MAH900A012CYV4S61V2F12FN"
title = "assumed on inst and bus; malformed waiver is R10201 (N14-L901, N14-L902)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-23T11:01:16Z"
updated = "2026-12-25T06:48:12Z"
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/src/cursor.rs", "crates/cuprite/cuprite-front/tests/**", "crates/cuprite/cuprite-board/**", "conformance/cuprite/**", "docs/spec/**", "changelog.d/**", "crates/cuprite/cuprite-front/src/lib.rs", "crates/cuprite/cuprite-front/src/waiver.rs"]

[[acceptance]]
text = "A malformed assumed(..) is R10201 syntax_unexpected naming the field, an unknown slug is R20201 name_unresolved with nearest names, inst and bus take assumed(net_unreachable, ..), another slug there is R25905 waiver_unused; rows N14-L901 and N14-L902 recorded"
bound = true
+++
