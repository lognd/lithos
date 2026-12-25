+++
id = "01MAP551X2GPS6CV7WHW8HA4RT"
title = "Random programs with handles never use one that is gone or in a wrong state"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:19Z"
updated = "2026-12-25T08:30:19Z"
idempotency_key = "plan-1-0-E-212"
aliases = ["plan E-212"]
labels = ["1.0", "area-e", "creates:tools/shapes_handles.py"]
scope = ["crates/quartzite/qz/tests/differential.rs", "crates/quartzite/quartzite-lir/src/interp.rs", "tools/shapes_handles.py"]

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP521G7NSA7ZYNSYS8E44CS"

[[links]]
kind = "blocked-by"
target = "01MAP529J43D0N55NFFWMXJ79E"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "There is a shape for each handle of 19.1a and for functions that take one. `qz check` and the reference of Release 8 give the same findings for 10,000 programs; in accepted ones each operation asks for its state in the interpreter and none asks in vain; the 34 wrong versions of the walk are found."
bound = false
+++

Part of: The nightly attacks have shapes and switches for outcomes, handles, faults and one-shots.

Rules: 39.2; 19.1a.

Red test: qz::differential::handles_agree_with_the_reference.

G2, G3 and G4. handles.py, paths.py and mutants.py of Release 8 are the reference. While a transfer runs, the interpreter refuses every access to its buffer.
