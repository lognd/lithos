+++
id = "01M9PBA5FS0RNRBNR45BTQK6A6"
title = "regolith-profile: numeric profile v1 constants, expm_van_loan, bisect_monotone, quantile, interpolate, validate_fp_env (T11a, IC-PROFILE)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-13T00:02:16Z"
updated = "2026-12-13T00:24:27Z"
labels = ["regolith"]
scope = ["crates/regolith/regolith-profile/**", "Cargo.lock"]

[[acceptance]]
text = "cargo test -p regolith-profile passes, including expm, bisection, interpolation, fp_env (T50805) and golden vectors"
bound = true
+++
