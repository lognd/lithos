+++
id = "01MA5J6ZREMGXHDJQGH6T1NF2C"
title = "regolith-rng: one abstraction level per vector test (COH003 on stream_derivation_matches_vectors_of_record)"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-18T21:51:28Z"
updated = "2026-12-25T06:46:16Z"
scope = ["crates/regolith/regolith-rng/src/lib.rs"]

[[acceptance]]
text = "stream_derivation_matches_vectors_of_record is split so each test is one abstraction level (stream key and counter, then block words), same vectors of record, frob check reports no COH003 on regolith-rng"
bound = true
+++
