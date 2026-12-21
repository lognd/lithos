+++
id = "01MACFWQX3DTKYS4NSJ38PDYB8"
title = "P0 cuprite board front parse of testpoint and assumed"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
reporter = "logandapp"
created = "2026-12-21T14:25:37Z"
updated = "2026-12-21T15:20:53Z"
labels = ["creates:crates/cuprite/cuprite-front/src/**", "creates:crates/cuprite/cuprite-front/tests/**"]
scope = ["crates/cuprite/cuprite-front/src/**", "crates/cuprite/cuprite-front/tests/**"]

[[acceptance]]
text = "cuprite_front::Board carries testpoint rows (name, net, class, side, bandwidth, inject) and assumed waiver records (slug, because, expires, at, owner); malformed assumed refuses at parse; skipped still names testpoint and assumed"
bound = true
+++
