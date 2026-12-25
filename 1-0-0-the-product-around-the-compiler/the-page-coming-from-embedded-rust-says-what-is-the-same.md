+++
id = "01MAP55SXC1MP118E0PWYN2RJ6"
title = "The page `coming from embedded Rust` says what is the same, what is gone and what is missing"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:44Z"
updated = "2026-12-25T08:30:44Z"
idempotency_key = "plan-1-0-D-222"
aliases = ["plan D-222"]
labels = ["1.0", "area-d", "creates:docs/coming_from_rust.md"]
scope = ["docs/coming_from_rust.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[acceptance]]
text = "Twenty pairs: `Peripherals::take()`, typed pins, RTIC tasks and locks, `async`, `?`, defmt, panic handlers, `unsafe`. That a handle has to be used up, while Rust only forbids a second use, gets its own paragraph. The last part lists what Rust has and 1.0 has not: crates, traits, other chips."
bound = false
+++

Part of: Whoever knows C, embedded Rust or an existing board finds a page that starts there.

Rules: quartzite 19.

Red test: tools/tests/test_run_page.py::test_the_page_coming_from_rust.

Every sentence about Rust needs a link to its book or to the page of RTIC or embassy; a wrong one costs all trust.
