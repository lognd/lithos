+++
id = "01M9P8RDC8FFK0SX46SHYMVAM9"
title = "regolith-rng: Philox4x32-10 keyed streams (T34a, IC-RNG)"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-12T23:17:37Z"
updated = "2026-12-12T23:17:37Z"
idempotency_key = "rng-t34a"
scope = ["crates/regolith/regolith-rng/**", "crates/regolith/regolith-hash/src/lib.rs", "Cargo.lock", "design/model.grmb"]

[[acceptance]]
text = "cargo test -p regolith-rng passes: Random123 known-answer vectors, rng_vector_01, stream stability"
bound = false
+++
