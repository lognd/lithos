+++
id = "01MAP55JDJTMV1PCQ8JAT7Z8H8"
title = "A healthy program is never reset by its watchdog, and a stuck task is found in the printed time"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:36Z"
updated = "2026-12-25T08:30:36Z"
idempotency_key = "plan-1-0-C-153"
aliases = ["plan C-153"]
labels = ["1.0", "area-c", "creates:crates/quartzite/qz/tests/attack_watchdog.rs"]
scope = ["crates/quartzite/qz/tests/attack_watchdog.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZBTYQBPFTVHXGXY0VVC8"

[[links]]
kind = "blocked-by"
target = "01MAP4ZRD098XXANFSA424Q9WX"

[[links]]
kind = "blocked-by"
target = "01MAP53A089JBEMJBQMXW3R10P"

[[links]]
kind = "blocked-by"
target = "01MAP53YAKPK345169WYJAZGQG"

[[links]]
kind = "blocked-by"
target = "01MAP549B1Q7DW1SJ86WBGS7C2"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "For each reference program and each part the emulator runs the watchdog at both ends of its clock band. No healthy run of an hour is reset; when a watched task is stopped at a random time, the reset comes within the time that the report prints."
bound = false
+++

Part of: One million accepted programs a night break no guarantee about waits, times, watchdog and data.

Rules: 21.4; 39.2.

Red test: qz::attack_watchdog.rs::both_ends_of_the_clock_band_reset_only_a_stuck_leaf.

An hour of a tick can be run faster: jump from interrupt to interrupt when the core sleeps. Include the first period after startup and a change of mode.
