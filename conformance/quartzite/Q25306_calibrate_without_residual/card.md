### Q25306 calibrate_without_residual
Status: current

Rule: calibrate field `<f>` states no residual, so the reading's bound is unchanged; add `residual +/-<e> source ".."` (quartzite 12.1). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): a `calibrate` block belongs to a sensor the program describes; on esc_a every sensor is chain-bound (D16). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
