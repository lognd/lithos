+++
id = "01MA4RT3A591R7GJ164E984DH8"
title = "pct initial value of a shared object (quartzite-front decl + quartzite-mid shared)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T14:27:32Z"
updated = "2026-12-25T06:44:38Z"
labels = ["creates:crates/quartzite/quartzite-mid/tests/shared*.rs", "creates:crates/quartzite/qz/tests/shared_pct.rs", "creates:conformance/quartzite/R25009_fixed_precision_lost__shared_pct*/**", "creates:conformance/quartzite/R25001_narrowing_without_mode__shared_pct*/**"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-front/tests/**", "crates/quartzite/quartzite-mid/tests/shared*.rs", "crates/quartzite/qz/tests/shared_pct.rs", "conformance/quartzite/Q25512_pct_literal_unitless__shared_pct*/**", "conformance/quartzite/R25009_fixed_precision_lost__shared_pct*/**", "conformance/quartzite/R25001_narrowing_without_mode__shared_pct*/**", "conformance/quartzite/Q25512_pct_literal_unitless__shared_initial_bare/accept/src/main.qz", "conformance/quartzite/Q25512_pct_literal_unitless__shared_initial_bare/card.md", "conformance/quartzite/Q25512_pct_literal_unitless__shared_initial_bare/expect.toml", "conformance/quartzite/Q25512_pct_literal_unitless__shared_initial_bare/refuse/src/main.qz", "crates/quartzite/quartzite-front/src/items/mod.rs"]

[[acceptance]]
text = "shared x: pct<u16> = 37.5%; (and pct8, ranged pct) builds with the exact mantissa stored (37.5% -> m=3750, bytes a6 0e), an excess-digit, out-of-range or bare-number initial is refused with the coded diagnostic, and the run-time test reads the stored value back; no rows needing L642/L643 are touched."
bound = true
+++
