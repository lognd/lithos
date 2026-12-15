### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: task parameters `Sensor<auto>`, `Latest<T>`, `Saturating<Pwm3>`, `Pwm`, `&ResetCause`. Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: each run argument has the parameter type. Refuse: a `Pwm` handle is passed for a `Sensor<auto>` parameter.
