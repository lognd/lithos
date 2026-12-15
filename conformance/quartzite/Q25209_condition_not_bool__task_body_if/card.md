### Q25209 condition_not_bool
Status: current

Rule: Q25209 condition_not_bool. Construct under test: task body compare and `if / else if`. Slice 3 wave W4.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the condition is a comparison. Refuse: the condition is a quantity.
