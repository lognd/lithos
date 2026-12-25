+++
id = "01MAP55B13Z2CVTJD4BHJ26FRH"
title = "In one million generated programs no response is longer than its printed bound"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:28Z"
updated = "2026-12-25T08:30:28Z"
idempotency_key = "plan-1-0-C-152"
aliases = ["plan C-152"]
labels = ["1.0", "area-c", "creates:crates/quartzite/qz/tests/attack_times.rs"]
scope = ["crates/quartzite/qz/tests/attack_times.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[links]]
kind = "blocked-by"
target = "01MAP4Z71CSQHK1WAXQ5R210BG"

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZAS7MVSVMFDSBWVB9HR"

[[links]]
kind = "blocked-by"
target = "01MAP531Y8QPED1B1XNE7SF84J"

[[links]]
kind = "blocked-by"
target = "01MAP53VTHP45QNEYXSHXPR4E2"

[[links]]
kind = "blocked-by"
target = "01MAP53YM0PWSEYD7FF76TA0S5"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "The generator writes task sets with sections, waits, handlers and joined levels; the emulator runs each one with releases that a search makes as bad as it can. In one million accepted programs no measured response is above the bound in the table."
bound = false
+++

Part of: One million accepted programs a night break no guarantee about waits, times, watchdog and data.

Rules: 21.3a; 39.2.

Red test: qz::attack_times.rs::a_thousand_seeds_stay_under_their_bounds.

Compare with the image, not with a model of the scheduler: the runtime code is what can be wrong. Print how close the worst case comes to the bound; a bound that is never nearer than twice is a finding.
