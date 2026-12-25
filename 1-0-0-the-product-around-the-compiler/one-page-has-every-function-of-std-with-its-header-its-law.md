+++
id = "01MAP554C2SEAXENN0P0F7ZP8M"
title = "One page has every function of std with its header, its law, its error and an example"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:21Z"
updated = "2026-12-25T08:30:21Z"
idempotency_key = "plan-1-0-D-187"
aliases = ["plan D-187"]
labels = ["1.0", "area-d", "creates:docs/std.md", "creates:tools/std_page.py", "creates:crates/quartzite/qz/tests/std_packages.rs"]
scope = ["docs/std.md", "tools/std_page.py", "crates/quartzite/qz/tests/std_packages.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP5298Z4CW16HWNWB0WSAXM"

[[links]]
kind = "blocked-by"
target = "01MAP52K5ECVZW3VWHQ9VNDGXR"

[[links]]
kind = "blocked-by"
target = "01MAP52RP5ZRKKPS0FAZV98GFN"

[[links]]
kind = "blocked-by"
target = "01MAP52T4HW0V8RVQNW45X4V9H"

[[links]]
kind = "blocked-by"
target = "01MAP52Y5T094BF1K3V3W6GYAJ"

[[links]]
kind = "blocked-by"
target = "01MAP5491RJA5JQ8QMH7J1JWAR"

[[links]]
kind = "blocked-by"
target = "01MAP54ZWN775W8ASK5DEGWHDN"

[[acceptance]]
text = "The page is made from the `///` texts of packages/std.*, so that no function is missing. Each example is run by the page runner. A `pub fn` without `///` text fails the gate."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: lithos 14.7.

Red test: qz::std_packages::every_public_function_has_a_text.
