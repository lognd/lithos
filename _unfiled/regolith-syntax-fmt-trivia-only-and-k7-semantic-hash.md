+++
id = "01M9P9KN1AQ2DK27WFAQ3WTP4P"
title = "regolith-syntax: fmt (trivia-only) and K7 semantic_hash normaliser (T08/T09)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-12T23:32:30Z"
updated = "2026-12-25T06:34:21Z"
idempotency_key = "regolith-syntax-fmt-k7"
scope = ["crates/regolith/regolith-syntax/**", "Cargo.lock"]

[[acceptance]]
text = "fmt idempotent and token-preserving over the conformance corpus; semantic_hash matches vector_k7_01 and is invariant under trivia changes; tests and clippy green"
bound = true
+++
