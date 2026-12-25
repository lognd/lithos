+++
id = "01M9QJRAX256CH9VDBZQN4FGE8"
title = "IC-QZ bump for N14-Q253 and N14-Q254: ClockPlan.apply as a list, SequenceFact settle count, FactDb divide accessor"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-13T11:31:35Z"
updated = "2026-12-25T06:37:27Z"
scope = ["docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-front/src/board/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/src/lib.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-front/tests/board.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "conformance/quartzite/_fixtures/g4/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md", "docs/notes/slice2_plan.md"]

[[acceptance]]
text = "Given N14-Q253 and N14-Q254, when IC-QZ and quartzite-front are read, then ClockPlan.apply is a list, SequenceFact holds the settle count and FactDb has a divide accessor, and freeze.rs pins them"
bound = true
+++

Decisions N14-Q253 and N14-Q254 (ticket ~MVX70PM) changed 16.1b: clock_solved apply is a list of peripheral.sequence, a fact sequence may carry settle(n, clock: sysclk), and an IP-block file holds divide { param: { field, by } }. IC-QZ (lithos 14.4, quartzite-front types.rs and facts/mod.rs, freeze.rs) still has apply: SeqRef and no settle or divide. Bump the frozen interface in its own ticket per agent_brief.
