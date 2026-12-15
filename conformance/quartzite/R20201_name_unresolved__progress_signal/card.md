### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: `progress <name>: on <signal> within <d> when ..`. Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the signal resolves and the item is listed unchecked. Refuse: the signal name does not exist.
