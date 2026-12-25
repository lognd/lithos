+++
id = "01MAP51KTXCWWB87M8ERQZY5NX"
title = "A case of stage 1 is judged by the parser alone and no longer waits for the rest of qz"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:26Z"
updated = "2026-12-25T08:28:26Z"
idempotency_key = "plan-1-0-F-020"
aliases = ["plan F-020"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/qz/tests/spelling_cases.rs", "crates/regolith/regolith-syntax/tests/corpus.rs", "crates/regolith/regolith-syntax/tests/corpus_baseline.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[acceptance]]
text = "Every quartzite case with `stage = 1` runs on the parser: the refuse side gives its code at its place, the accept side no message. The PENDING list of spelling_cases.rs holds no stage 1 case of a code of 1.0 any more."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: lithos 11.11; quartzite 32 stage 1.

Red test: qz::spelling_cases::every_stage_1_case_holds_on_both_sides.

Today the accept side must pass the whole of `qz check`, so 50 cases wait for functions, chains and takes. The refuse side already names the place.
