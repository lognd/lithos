+++
id = "01MA1JCEQD5ZGNNGCC7F40W6E2"
title = "cup: E4 C50401 from-list entry that is no diode (or_entry_not_diode)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T08:37:30Z"
updated = "2026-12-25T06:42:12Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "or_entry_not_diode_refused: a from list of more than one entry with a part-pin entry whose facet class is not diode is C50401 rail_source naming the rail and the entry (note or_entry_not_diode)"
bound = true

[[acceptance]]
text = "diode_and_port_entries_accepted: diode-class entries and port-role entries are not refused; a rail with arbitrated_by is not read"
bound = true

[[acceptance]]
text = "corpus_case_passes: C50401_rail_source__or_entry_not_diode runs both sides"
bound = true
+++
