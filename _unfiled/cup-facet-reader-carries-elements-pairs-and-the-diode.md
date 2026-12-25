+++
id = "01MA25ESEYDVY4CKGADFF1E13R"
title = "cup: facet reader carries elements pairs and the diode cathodes"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-17T14:10:49Z"
updated = "2026-12-25T06:42:30Z"
scope = ["crates/cuprite/**", "changelog.d/**", "docs/spec/cuprite/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "elements_read: a facet row elements: [a1 <-> k, a2 <-> k] is carried as ordered pin pairs; a diode facet names its cathode pins (the second pin of each element, or k with no elements)"
bound = true

[[acceptance]]
text = "hash_unchanged: the facet text (what the hash covers) of every fixture and lib facet is byte-identical before and after"
bound = true

[[acceptance]]
text = "unread_stays_named: a non-bracket elements value (elements: n) and a malformed pair are not carried and not refused"
bound = true
+++
