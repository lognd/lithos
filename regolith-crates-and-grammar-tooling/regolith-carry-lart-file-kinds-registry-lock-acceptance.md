+++
id = "01M9PB7H9SPY6ZCZ07ZYVMHYNS"
title = "regolith-carry: .lart file, kinds registry, Lock, acceptance, integrity, freshness (T05, IC-CARRY)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-13T00:00:50Z"
updated = "2026-12-25T06:34:32Z"
idempotency_key = "regolith-carry-T05"
scope = ["crates/regolith/regolith-carry/**", "Cargo.lock"]

[[acceptance]]
text = "cargo test and clippy -D warnings pass for regolith-carry: R00801-R00813 acceptance refusals, vector_02 canonical_body and hash, print(parse(x)) round trip, tamper refusal (hand_edited), freshness, Lock parse/print/lock_hash and M00108"
bound = true
+++
