### Q25102 const_not_fit_destination
Status: current

Rule: Q25102 const_not_fit_destination. Construct under test: `const n: int<1..=32> = 7`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the value is in the range. Refuse: it is 40.
