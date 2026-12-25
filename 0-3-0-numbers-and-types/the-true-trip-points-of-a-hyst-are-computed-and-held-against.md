+++
id = "01MAP52Z0KF2AF3QR7CNGD0KR8"
title = "The true trip points of a `hyst` are computed and held against `trip_within`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:10Z"
updated = "2026-12-25T08:29:10Z"
idempotency_key = "plan-1-0-N-084"
aliases = ["plan N-084"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/trip.rs"]
scope = ["crates/regolith/regolith-uncertain/src/band.rs", "conformance/quartzite/Q25605_hyst_edge_unreachable/**", "conformance/quartzite/Q25611_hyst_trip_outside_tolerance/**", "conformance/quartzite/Q27211_decision_hyst_trip_tolerance_missing/**", "crates/quartzite/quartzite-front/src/typer/trip.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52S8AXND1Y6SQ18QM973B"

[[acceptance]]
text = "The points equal a search over all counts and all errors inside the bound; a point outside `trip_within` is Q25611 with its number, no `trip_within` on a bounded reading is Q27211, and an edge that the converter cannot reach is Q25605."
bound = false
+++

Part of: A stored mode does what its words say: debounce, hysteresis, restart.

Rules: 10.2.

Red test: quartzite-front::typer::trip_points_equal_a_search.

Codes: Q25605 Q25611 Q27211.

10.2 gives the closed form: `x + e(x) = edge`, then `t + e(t) = x`. The numbers 2966.7mV and 152.0mV of the text are the first test.
