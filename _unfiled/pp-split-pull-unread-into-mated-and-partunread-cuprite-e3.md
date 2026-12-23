+++
id = "01MAGJ8MPHWBMFDJZW6Q0N98C3"
title = "PP: split Pull::Unread into Mated and PartUnread (cuprite E3)"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
reporter = "logandapp"
created = "2026-12-23T04:24:01Z"
updated = "2026-12-23T04:24:54Z"

[[acceptance]]
text = "Pull has Mated (port role, connector, cable) and PartUnread (part not read); Mated names pull_path and E3 unproved <net>.far_side_pull; PartUnread names pull_part_unread, makes netlist incomplete, unproved <part>.facet; both name both, pull_path first"
bound = false

[[acceptance]]
text = "Seven pull_path.rs red tests green; C50302 and C51002 behavior unchanged"
bound = false
+++
