+++
id = "01MAP52S8AXND1Y6SQ18QM973B"
title = "`hyst` sets and clears only when the reading is certainly past its edge"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:05Z"
updated = "2026-12-25T08:29:05Z"
idempotency_key = "plan-1-0-N-083"
aliases = ["plan N-083"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/body/compare.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "conformance/quartzite/Q25604_hyst_band_empty/**", "conformance/quartzite/Q25612_hyst_edge_not_certain/**", "conformance/quartzite/Q25613_store_mode_feed_spelling/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50YAS2C2KQZF43QD7X7WD"

[[acceptance]]
text = "`static low: bool hyst(on: hi < 3100mV, off: lo > 3500mV, trip_within: 300mV) = false;` with `low.feed(r);` builds and equals the definition on a walk over all counts; crossed edges are Q25604, `on: hi > x` is Q25612 and `low = r;` is Q25613."
bound = false
+++

Part of: A stored mode does what its words say: debounce, hysteresis, restart.

Rules: 10.2.

Red test: quartzite-mid::body::hysteresis_equals_its_definition.

Codes: Q25604 Q25612 Q25613.

Two comparisons of counts with constants rounded to the safe side, as `if v.hi < x` does today (body/compare.rs), and one byte of state. It is the battery failsafe of quad_fc.
