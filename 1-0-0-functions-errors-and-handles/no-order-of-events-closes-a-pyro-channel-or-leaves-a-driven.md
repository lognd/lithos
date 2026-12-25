+++
id = "01MAP55P389YK3MHC25K715GS8"
title = "No order of events closes a pyro channel or leaves a driven pin unsafe after a fault"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:40Z"
updated = "2026-12-25T08:30:40Z"
idempotency_key = "plan-1-0-E-213"
aliases = ["plan E-213"]
labels = ["1.0", "area-e", "creates:tools/shapes_faults.py"]
scope = ["crates/quartzite/qz/tests/differential.rs", "tools/shapes_faults.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5YDW0F63BNQ6N24FVVC"

[[links]]
kind = "blocked-by"
target = "01MAP4ZW7EVWABJGAPQY4JZ0DM"

[[links]]
kind = "blocked-by"
target = "01MAP533CZ038T1XV7TP9DT9QP"

[[links]]
kind = "blocked-by"
target = "01MAP53635AJF5PEGGPCZHBBSD"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "A fault, a change of mode and the end of the hold time are put at every instruction between `arm` and the end of `fire`: the fire pin is closed only between a `fire` that found the channel armed and its end; after each fault all driven pins are safe and the record names the fault."
bound = false
+++

Part of: The nightly attacks have shapes and switches for outcomes, handles, faults and one-shots.

Rules: 39.2; 19.4; 23.3.

Red test: qz::differential::no_order_of_events_closes_a_pyro_channel.

Rulings: E-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

G4 and G12. The model that says what is right comes with the answer to E-Q7. The switches: hold time, wait between the two acts, list of modes, pins of the panic path.
