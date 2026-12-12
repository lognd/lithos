### Q18211 probe_compiled_out
Status: current

Rule: release-variant test reads a probe compiled out of release (not listed in `budget { probes: [..] }`) (quartzite 28.4). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): needs a release-variant test; how a test selects the `release` variant and a minimal release workspace are not printed (28.4; D5). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
