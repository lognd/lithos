+++
id = "01MAP521SFSZSCS9WYGBVH3HST"
title = "A result that can fail is two words: which case it is, then the value"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:41Z"
updated = "2026-12-25T08:28:41Z"
idempotency_key = "plan-1-0-E-034"
aliases = ["plan E-034"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5216QRM4SXNKSEJ9CCV37"

[[acceptance]]
text = "`let r = read(raw);` holds the case and the value, and a wider set changes neither; for every raw in 0..=255 both words are those of the table in the interpreter and on the emulator; both sides of the cases Q25802 and Q25813 pass."
bound = false
+++

Part of: An outcome is one flat value from the function that returns it to the place that handles it.

Rules: 23.1; 29.5.

Red test: quartzite-mid::fnlower::an_outcome_is_its_case_number_and_its_value.

Codes: Q25802 Q25813.

Rulings: E-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

It fits N14-L450: the case is result 0, the value follows. On an error the value word is not written, and nothing may load it before the case is known. A record as value takes the next words.
