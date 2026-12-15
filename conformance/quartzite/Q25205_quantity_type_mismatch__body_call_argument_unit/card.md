### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: task body `let`, calls and arithmetic. Slice 3 wave W4.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: every argument has the parameter quantity. Refuse: one argument is a current where a voltage is expected.
