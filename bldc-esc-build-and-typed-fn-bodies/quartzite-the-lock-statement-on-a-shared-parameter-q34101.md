+++
id = "01M9ZNGD62CS7PGCJNPKG76GYR"
title = "quartzite: the lock statement on a shared parameter, Q34101 names the object (21.1)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T14:53:36Z"
updated = "2026-12-25T06:41:15Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "conformance/lithos/**", "docs/spec/**", "changelog.d/**"]

[[acceptance]]
text = "A lock n [budget d] { .. } statement on a shared T parameter: inside it n is read as a value and written with n = e; and n +|= e; (saturating); lowered with the lock elided (one core, object within atomic_width, no more urgent context names the object)"
bound = true

[[acceptance]]
text = "Outside a lock the bare access stays Q34101 shared_access_outside_lock and the message names both the parameter and the shared object of the run line; the old Q34101 conformance case runs"
bound = true

[[acceptance]]
text = "Undecidable forms stay refused by name: a lock body that needs a raise (a more urgent context names the object), n.read(), lock (a, b), wider than atomic_width, more than one core"
bound = true
+++
