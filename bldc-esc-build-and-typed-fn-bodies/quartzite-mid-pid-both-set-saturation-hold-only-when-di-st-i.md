+++
id = "01MA4W9MPFPP6G2YYRZDDJCTDZ"
title = "quartzite-mid pid: both-set saturation hold only when di * st.i >= 0 (N14-L601)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-18T15:28:27Z"
updated = "2026-12-25T06:44:53Z"
scope = ["crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-mid/src/body/model.rs", "crates/quartzite/quartzite-mid/tests/pid.rs", "crates/quartzite/quartzite-mid/tests/helpers.rs", "conformance/lithos/differential/qz_g1_noclaims/golden.txt", "conformance/lithos/differential/qz_g1_rename/golden.txt", "conformance/quartzite/_fixtures/differential/esc_noclaims/golden.txt", "crates/quartzite/qz/tests/differential.rs"]

[[acceptance]]
text = "Vector E1-E13 (E7a for E7), S1-S5, H1-H6 pass in the lowering run, the oracle and written expectations; E2 E3 E6 E7a E8 E10 E12 seen red on unchanged code; single-flag and no-flag behaviour unchanged; qz examples green"
bound = true
+++
