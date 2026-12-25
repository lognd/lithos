+++
id = "01MAP4YW5PVV8EKD1A3ZDXBZG7"
title = "An item takes only its own clauses and keys, and a misspelt clause word is answered with the right one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:56Z"
updated = "2026-12-25T08:26:56Z"
idempotency_key = "plan-1-0-F-016"
aliases = ["plan F-016"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs"]
scope = ["crates/regolith/regolith-syntax/src/keywords.rs", "crates/regolith/regolith-syntax/src/check.rs", "docs/spec/lithos/registry/keywords.tsv", "crates/regolith/regolith-syntax/src/tree.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YTP0EZTCGCMJ4P806389"

[[acceptance]]
text = "`run blink(board.led) evry 500ms` is R10212 at `evry` with the fix `every`; `let a = x as u8;` is refused at `as` and names what may follow a `let`; `every` without a duration, or twice, is refused; the six programs are accepted."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: lithos 3.3; grammar checks 4, 5, 7, 14; Refusals step 4.

Red test: regolith-syntax::tree::a_clause_of_another_head_is_refused.

Codes: R10212.

The table has the owner of each clause word (column `introducer`) and its arity; both columns were filled from the corpus, so read each row before use. Today `evry` ends as `not built`.
