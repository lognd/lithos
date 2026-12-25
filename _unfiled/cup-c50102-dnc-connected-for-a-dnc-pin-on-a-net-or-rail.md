+++
id = "01MA2B2PQGSPM9HA2RTZGVAJ7R"
title = "cup: C50102 dnc_connected for a dnc pin on a net or rail"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T15:49:05Z"
updated = "2026-12-25T06:42:38Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "dnc_connected: a pin of facet kind dnc that is a member of a net or rail is refused C50102 at the pin"
bound = true

[[acceptance]]
text = "five_examples_identical: cup check of the five examples is unchanged"
bound = true
+++
