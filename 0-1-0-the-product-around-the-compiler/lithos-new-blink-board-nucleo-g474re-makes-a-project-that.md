+++
id = "01MAP4ZTW2YF6S6AHAR1KJZYVY"
title = "`lithos new blink --board nucleo_g474re` makes a project that passes its own test"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:28Z"
updated = "2026-12-25T08:27:28Z"
idempotency_key = "plan-1-0-D-031"
aliases = ["plan D-031"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/new.rs", "creates:crates/lithos/lithos-cli/tests/new_verb.rs", "creates:packages/boards/**"]
scope = ["crates/lithos/lithos-cli/src/new.rs", "crates/lithos/lithos-cli/tests/new_verb.rs", "packages/boards/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP4Z9MZ2BDT0TJQZBYSP6VJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZDFSX22NJS1ZPHCW3XWM"

[[links]]
kind = "blocked-by"
target = "01MAP4ZT21K1RAGAG6QW0A2SJC"

[[acceptance]]
text = "It makes lithos.toml, nucleo_g474re.cup with its part files, blink.qz, tests/blinks.qz and .gitignore and prints the next two commands; `lithos test` in it ends with 0. A directory that is not empty is refused and stays as it was. Without a board, or with an unknown one, it lists the boards."
bound = false
+++

Part of: `lithos new` makes a project that checks, builds and passes its test at once.

Rules: lithos 10.1, 10.2 Members.

Red test: lithos-cli::new_verb::a_new_project_passes_its_own_test.

Rulings: D-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

One folder with `members = ["."]` checks and builds today (tried on Dec 25). The directory gives the program its name: refuse `My Blink` with the rule for names. All files or none, through lithos-io. No git.
