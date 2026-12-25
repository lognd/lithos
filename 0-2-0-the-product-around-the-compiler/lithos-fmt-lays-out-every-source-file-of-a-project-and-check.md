+++
id = "01MAP51G22STB83WPZGJ6D9FWW"
title = "`lithos fmt` lays out every source file of a project, and `--check` names those it would change"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:22Z"
updated = "2026-12-25T08:28:22Z"
idempotency_key = "plan-1-0-D-051"
aliases = ["plan D-051"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/fmt.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "conformance/lithos/M00124_fmt_noncanonical/**", "crates/lithos/lithos-cli/tests/fmt.rs"]

[[acceptance]]
text = "`lithos fmt` in a copy of examples/blinky changes blanks only, a second run changes nothing, and the image keeps its bytes. `--check` ends with M00124, the file and its first line that differs. Both sides of the case run."
bound = false
+++

Part of: Layout, explanations, pin table and release are verbs of the same command.

Rules: lithos 3.2, 10.1.

Red test: conformance/lithos/M00124_fmt_noncanonical.

Codes: M00124.

regolith-syntax::fmt(src, product) exists with its tests; the verb is a walk over the members, all files or none, through lithos-io. What the layout is belongs to area F, and the verb can land before its last rules.
