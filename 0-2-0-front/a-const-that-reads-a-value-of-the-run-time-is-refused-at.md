+++
id = "01MAP51R3T7286ABXR2A46XPNP"
title = "A `const` that reads a value of the run time is refused at that value"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:31Z"
updated = "2026-12-25T08:28:31Z"
idempotency_key = "plan-1-0-F-100"
aliases = ["plan F-100"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/src/items/fneval.rs", "conformance/lithos/R20303_let_const_mixed"]

[[links]]
kind = "blocked-by"
target = "01MAP51HGA0PQG1DR78QA439SV"

[[acceptance]]
text = "`const c = board.reset_cause;`, `const v = batt.read();` and an array length that names a `let` are R20303 at the name, with the fix `let`; a `const` over consts, `sqrt` and `board.i_a` facts passes."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 11, 19.1; lithos 4.11.

Red test: conformance/lithos/R20303_let_const_mixed.

Codes: R20303.

The case is a stub: write it. The set of build-time values is closed: literals, consts, total std functions, board and part facts.
