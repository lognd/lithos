### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: `fn` with `+/- auto` parameters and result (`clarke_park`). Slice 3 wave W6.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the arguments have the parameter quantities. Refuse: one has another.
