+++
id = "01MAP54VECCS3G96ADTTCZT02Z"
title = "`lithos show parts` lists the chips, parts and boards that the program brings"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:12Z"
updated = "2026-12-25T08:30:12Z"
idempotency_key = "plan-1-0-D-024"
aliases = ["plan D-024"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/show_verb.rs", "creates:crates/lithos/lithos-packages/**"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/show_verb.rs", "crates/lithos/lithos-packages/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[acceptance]]
text = "One line each: name, maker and number, what it is. `lithos show parts stm32` shows those with this piece in name or number; `lithos show parts lib.st.stm32g474ret6` prints its pins with their functions and the documents behind its numbers. An unknown name lists the nearest."
bound = false
+++

Part of: Every package lies once in the repository and travels inside the program.

Rules: lithos 10.1.

Red test: lithos-cli::show_verb::a_part_is_found_by_a_piece_of_its_name.

The first question of an engineer: does it know my chip? 1.0 knows four processors; for any other the last line names the page that says what a chip file takes.
