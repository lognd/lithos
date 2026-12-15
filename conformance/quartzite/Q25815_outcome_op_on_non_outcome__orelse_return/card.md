### Q25815 outcome_op_on_non_outcome
Status: current

Rule: Q25815 outcome_op_on_non_outcome. Construct under test: task body `orelse return`. Slice 3 wave W4.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the left side is an outcome or optional. Refuse: the left side is a plain value.
