+++
id = "01MAP51H7QYQ6M0P9RCHZ2F2NA"
title = "A claim stands at the top level or in a bring-up test, and gives the handle that the table of the part has"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:28:24Z"
updated = "2026-12-25T08:28:24Z"
idempotency_key = "plan-1-0-E-406"
aliases = ["plan E-406"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP50Q6RZD5K2CT0FBZZJ7F1"

[[acceptance]]
text = "The case Q43021_claim_not_at_top_level passes on both sides; a claim of a flash or of a DMA channel gives the handle and the state of the table, and one that the part does not have is refused at its name."
bound = false
+++

Part of: A handle is never used after it is gone or in a wrong state, and every way out leaves what the header promises.

Rules: 19.1; 19.1a.

Red test: conformance/quartzite/Q43021_claim_not_at_top_level.

Release 8, step 6. A claim in a body would run each time; the board is known when the program is built, so nothing has to be asked for at run time.
