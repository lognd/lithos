### Q07104 fact_unused_pin_policy_missing
Status: current

Rule: board lists unused pins and the program states no policy; write `unused pins: input pull_down | analog` beside `runtime { }` (quartzite 16.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the CARDS.md prelude always writes `unused pins: input pull_down;`, with no rule to omit it, so a refusing source cannot lack the policy (D1). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
