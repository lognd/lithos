### Q02101 entry_fact_destroyed
Status: current

Rule: fact destroyed by entry state relied on (quartzite 16.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a bootloader profile with a `destroys` fact and an `entry: via(..)` line; the entry line sits next to `runtime { }` and the bootloader profile is a fact file (D1, D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
