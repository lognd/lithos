+++
id = "01MAP52ZKAS67ZRDXCZTBJTCN2"
title = "A one-shot can be armed only in a mode that names it, and leaving that mode disarms it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:11Z"
updated = "2026-12-25T08:45:56Z"
idempotency_key = "plan-1-0-C-073"
aliases = ["plan C-073"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/modes.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/modes.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP52D5QVXJDZ52SCDFSPMDQ"

[[links]]
kind = "blocked-by"
target = "01MAP52KR3002DDQQQTME1D991"

[[links]]
kind = "blocked-by"
target = "01MAP52QGYXZHCWHJ0KMJ2JE05"

[[links]]
kind = "blocked-by"
target = "01MAP52TQ3HQ76SZCCDEZ6255P"

[[acceptance]]
text = "In apogee_fc `arms [sq_a, sq_b]` stands in `flight`. A task that arms `sq_a` and is released in a mode without that line is refused at the build (rule 3 of 19.4), and the change out of `flight` disarms both before the first release of the next mode."
bound = false
+++

Part of: A program has modes, and a mode says which contexts run.

Rules: 19.4; 20.6.

Red test: quartzite-mid::modes.rs::leaving_a_mode_disarms_its_one_shots.

Rulings: C-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

The disarm is a step of the change of mode in the tick, not of a task. A panic disarms them as well: put both into one list of safe levels. An `Armed` token that a stopped task still holds is spent by the disarm.
