### Q07104 fact_unused_pin_policy_missing
Status: current

Rule: board lists unused pins and the program states no policy; write `pins.unused: pull_down | analog` in the `policy` block (quartzite 16.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the CARDS.md prelude always writes `pins.unused: pull_down` (in its `policy` line), with no rule to omit it, so a refusing source cannot lack the policy (D1). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
