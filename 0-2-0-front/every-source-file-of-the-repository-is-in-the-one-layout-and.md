+++
id = "01MAP51RD135TZ0TDKSV293DBJ"
title = "Every source file of the repository is in the one layout, and CI keeps it there"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:31Z"
updated = "2026-12-25T08:28:31Z"
idempotency_key = "plan-1-0-F-134"
aliases = ["plan F-134"]
labels = ["1.0", "area-f"]
scope = ["examples", "conformance", ".github/workflows/ci.yml"]

[[links]]
kind = "blocked-by"
target = "01MAP51G22STB83WPZGJ6D9FWW"

[[links]]
kind = "blocked-by"
target = "01MAP51HSE7TM1EJWHV5Y5WR3C"

[[links]]
kind = "blocked-by"
target = "01MAP51M3S49H4P42716N945ZK"

[[acceptance]]
text = "`lithos fmt --check` passes over examples, conformance and fixtures (but for the cases about layout, listed by name) and runs in CI; the hand-aligned run line of blinky is gone."
bound = false
+++

Part of: The formatter gives each file its one layout and never changes a word.

Rules: lithos 10.1.

Red test: lithos-cli::fmt::the_repository_is_formatted.

Places in `expect.toml` files move with the text: change them by script. Do it once and early, before the new programs are written.
