### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: task body `v.hi`, `.wind(n)` and `&st_d`. Slice 3 wave W4.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the members and the state resolve. Refuse: one member does not exist.
