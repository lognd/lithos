+++
id = "01MAP55972TTEW51G514HBR22C"
title = "The generator writes whole programs in all forms of 1.0, and most of them are accepted"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:26Z"
updated = "2026-12-25T08:30:26Z"
idempotency_key = "plan-1-0-V-119"
aliases = ["plan V-119"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-attack/**"]
scope = ["crates/quartzite/quartzite-attack/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[links]]
kind = "blocked-by"
target = "01MAP54XBGQNKHRNJW5YEFVXS3"

[[links]]
kind = "blocked-by"
target = "01MAP54YPFXE26RRDF1W7H1J34"

[[links]]
kind = "blocked-by"
target = "01MAP551KJB7X0A5A19Y720BR1"

[[links]]
kind = "blocked-by"
target = "01MAP551X2GPS6CV7WHW8HA4RT"

[[links]]
kind = "blocked-by"
target = "01MAP553DHCQD36DG2ZDYQ7RVM"

[[acceptance]]
text = "Of 10 000 programs with tasks, handlers, locks, queues, waits, sensors and buses at least 60 percent are accepted and run for 20 ms on the model. A table counts each form of the grammar of 1.0 and none stands at 0; each code that guards G1 to G12 occurs."
bound = false
+++

Part of: Each guarantee is attacked by programs that are made for it.

Rules: 39.2.

Red test: quartzite-attack::generator::every_form_occurs_and_most_programs_pass.

Rulings: V-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Build from types and resources downwards so that a program is right by design, then break half of them by one edit: the checker should refuse the edit. Text made from the grammar alone is refused almost always.
