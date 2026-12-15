### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: `variant release within(<name>)`. Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the name is an `unmodelled` item. Refuse: it is not.
