### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: `const v: V<fixed<i16, 10>> = 24V`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the unit matches the quantity. Refuse: the value is in amperes.
