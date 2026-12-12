### Q25405 anytime_target_unreachable
Status: current

Rule: anytime until-target unreachable within the budget (quartzite 15.6). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): whether an `until err <= e` target is reachable "within the budget" depends on which budget (the context budget or a `within`) 15.6 does not say, and on the cover numbers of 20.4 (D17). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
