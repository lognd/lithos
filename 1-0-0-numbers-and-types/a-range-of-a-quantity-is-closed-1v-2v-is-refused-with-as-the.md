+++
id = "01MAP563AME9W6MKPPYM4MAQ0T"
title = "A range of a quantity is closed: `1V..2V` is refused with `..=` as the fix"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:53Z"
updated = "2026-12-25T08:30:53Z"
idempotency_key = "plan-1-0-N-030"
aliases = ["plan N-030"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "conformance/lithos/R25415_interval_half_open_quantity/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP50VP1GYH49NHSGD1ZK3VT"

[[acceptance]]
text = "`limits: -12V..12V` in a `PidCfg` and `at: 0.9kHz..1.1kHz` in a claim are R25415 at the `..`, as errors with exit 1 and with `..=` as the fix; `for i in 0..8` stays legal, and the case uses the first of them."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: lithos 3.4; 11.1.

Red test: conformance/lithos/R25415_interval_half_open_quantity.

Codes: R25415.

`limits: -12V..12V` is accepted without a word today. The register calls R25415 a `report`; 1.0 has no warnings, so it is an error. The case of today needs a constant of type `Interval<V>`, which 1.0 does not have.
