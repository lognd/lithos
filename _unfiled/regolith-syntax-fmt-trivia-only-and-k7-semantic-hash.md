+++
id = "01M9P9KN1AQ2DK27WFAQ3WTP4P"
title = "regolith-syntax: fmt (trivia-only) and K7 semantic_hash normaliser (T08/T09)"
type = "task"
category = "in-progress"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-12T23:32:30Z"
updated = "2026-12-12T23:32:34Z"
idempotency_key = "regolith-syntax-fmt-k7"
scope = ["crates/regolith/regolith-syntax/**", "Cargo.lock"]

[[acceptance]]
text = "fmt idempotent and token-preserving over the conformance corpus; semantic_hash matches vector_k7_01 and is invariant under trivia changes; tests and clippy green"
bound = false
+++
