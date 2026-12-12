### Q10002 bringup_at_release
Status: current

Rule: `--release` build of a program that carries the `bringup` profile (checked over the whole release closure) (quartzite 27.3a). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): needs a minimal `--release` workspace; sections 26, 27.2 and 28 print no complete `variant release { .. }` block, so the other release-gate codes of an otherwise empty program are unknown (D5); the refusing run is `check --release` of a `#![profile(bringup)]` program. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
