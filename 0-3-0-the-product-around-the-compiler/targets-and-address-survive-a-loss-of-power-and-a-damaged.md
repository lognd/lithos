+++
id = "01MAP532H2FWN06BFR00NC8QCZ"
title = "Targets and address survive a loss of power, and a damaged record gives the defaults"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:14Z"
updated = "2026-12-25T08:45:58Z"
idempotency_key = "plan-1-0-D-145"
aliases = ["plan D-145"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/grow_parts.rs"]
scope = ["examples/grow_node/firmware/**", "crates/quartzite/qz/tests/grow_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52PYMNFGFYPWFEJB96A76"

[[links]]
kind = "blocked-by"
target = "01MAP52VVW2T7P98R92DCVNWNR"

[[links]]
kind = "blocked-by"
target = "01MAP52WQ66K7MJZABFJ8HZH2B"

[[links]]
kind = "blocked-by"
target = "01MAP5WZS7T1WTDZVB9JFNAPWB"

[[links]]
kind = "blocked-by"
target = "01MAP5X0QA2YW8AFGZ3ZSN1X9P"

[[acceptance]]
text = "The record in the flash of the chip has a version and a check sum. After a power cut during a store the old or the new record is there. A record of another version or with a wrong sum gives the defaults, and the state says so on both buses."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: quartzite 25.1.

Red test: qz::grow_parts::a_power_cut_keeps_the_old_or_the_new_record.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Store only what changed: a master that writes the same target every second would wear out the page in days.
