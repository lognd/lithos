+++
id = "01MAP53H5CZKVE5H39CB3YDW0V"
title = "`now()` is one clock of 64 bits, and the difference of two readings is a duration"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:29Z"
updated = "2026-12-25T08:29:29Z"
idempotency_key = "plan-1-0-N-089"
aliases = ["plan N-089"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-mid/src/body/time.rs", "creates:crates/quartzite/quartzite-mid/tests/time.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-mid/src/body/time.rs", "crates/quartzite/quartzite-mid/tests/time.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP52J9C8FF5Z1QKB7W27DHC"

[[links]]
kind = "blocked-by"
target = "01MAP538SM17D3APVSJPRE628D"

[[acceptance]]
text = "`t0 = now();` in one release and `if now() - t0 > 5s { .. }` in a later one build in apogee_fc and hold in the emulator when the count starts 3 ticks before 2^32; a number stored in an `Instant` is R25301 and `t0 + t0` is refused."
bound = false
+++

Part of: Time is one count, and a wait is never shorter than it says.

Rules: 13.1; 20.0.

Red test: quartzite-mid::time::an_age_across_two_to_the_32.

Rulings: N-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

`now` is R20201 today. A read of two words needs the masked section or a high-low-high read. A difference is signed: a stamp from another task may be younger.
