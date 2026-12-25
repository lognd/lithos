+++
id = "01MAP54Z9RV7AJ3CQ773M7SPXK"
title = "`lithos explain Q25207` prints the rule, a wrong program and the right one"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:16Z"
updated = "2026-12-25T08:30:16Z"
idempotency_key = "plan-1-0-D-052"
aliases = ["plan D-052"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/explain_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/regolith/regolith-diag/src/registry.rs", "crates/lithos/lithos-cli/tests/explain_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54RPACJC5YXYBJQH1ZQQ0"

[[links]]
kind = "blocked-by"
target = "01MAP54XY5FCRM382YFYWVVGQX"

[[acceptance]]
text = 'For every code of 1.0 it prints one sentence, the wrong lines, the right lines and the name of the page, without a network; the slug works like the number. `lithos explain R10214 "&&"` prints the row of this foreign spelling alone. An unknown code lists the nearest.'
bound = false
+++

Part of: Layout, explanations, pin table and release are verbs of the same command.

Rules: lithos 4.11, 10.1.

Red test: lithos-cli::explain_verb::every_code_of_1_0_has_both_programs.

Registry::explain(code or slug) exists and gives the text of CODES.md, which is one long sentence today.
