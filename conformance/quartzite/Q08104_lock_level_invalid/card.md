### Q08104 lock_level_invalid
Status: current

Rule: `.locked(level: n)` with `n` not 1 or 2 (quartzite 26). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the code row is the only definition: section 26 has no `.locked(level: n)` grammar or example, so the debug policy line cannot be spelled (D6). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
