### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: a value written as a method chain `f(..).g(..)`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: each member of the chain resolves. Refuse: the second member does not exist.
