### Q08105 lock_step_missing
Status: current

Rule: release variant with `debug: .locked` and no `provision { lock: after bench }` entry, or a `.locked` policy whose `--release` build resolves to the default build (quartzite 26). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the code row is the only definition: section 26 has no `provision { lock: after bench }` grammar or example (D6); also needs a minimal `--release` workspace; sections 26, 27.2 and 28 print no complete `variant release { .. }` block, so the other release-gate codes of an otherwise empty program are unknown (D5). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
