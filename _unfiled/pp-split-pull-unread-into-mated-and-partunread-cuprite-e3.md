+++
id = "01MAGJ8MPHWBMFDJZW6Q0N98C3"
title = "PP: split Pull::Unread into Mated and PartUnread (cuprite E3)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-23T04:24:01Z"
updated = "2026-12-25T06:47:59Z"
scope = ["crates/cuprite/cuprite-board/src/erc.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/pull_path.rs", "crates/cuprite/cuprite-board/tests/pull_path.rs"]

[[acceptance]]
text = "Pull has Mated (port role, connector, cable) and PartUnread (part not read); Mated names pull_path and E3 unproved <net>.far_side_pull; PartUnread names pull_part_unread, makes netlist incomplete, unproved <part>.facet; both name both, pull_path first"
bound = true

[[acceptance]]
text = "Seven pull_path.rs red tests green; C50302 and C51002 behavior unchanged"
bound = true
+++
