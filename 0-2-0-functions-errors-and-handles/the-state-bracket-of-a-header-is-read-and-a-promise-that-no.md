+++
id = "01MAP50PMXZN2JQQ7GN2QF1MVF"
title = "The state bracket of a header is read, and a promise that no caller could use is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:27:56Z"
updated = "2026-12-25T08:27:56Z"
idempotency_key = "plan-1-0-E-402"
aliases = ["plan E-402"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/qz/tests/spelling_cases.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXPE8HV3RB63WKF387AF"

[[acceptance]]
text = "The cases Q20323_borrowed_state_set_undecided, Q20325_transition_not_on_mut, R20201_name_unresolved__state_of_a_handle and Q20001_tier_type_feature_not_in_tier__transfer_leaves_its_body pass on both sides; &Flash[Locked | Unlocked] is accepted."
bound = false
+++

Part of: A handle is never used after it is gone or in a wrong state, and every way out leaves what the header promises.

Rules: 19.1a What a header promises.

Red test: conformance/quartzite/Q20325_transition_not_on_mut.

Codes: Q20323.

Release 8, step 2. Start: items/stateform.rs, whose unit test refuses &Valve[Open | Closed] today and has to accept it.
