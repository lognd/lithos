### Q07104 fact_unused_pin_policy_missing
Status: current

Rule: Q07104 fact_unused_pin_policy_missing. Construct under test: `pins.unused: pull_down` as a policy entry of the program. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the program writes `pins.unused: pull_down`. Refuse: neither the program nor the carry gives an unused-pin mode.
