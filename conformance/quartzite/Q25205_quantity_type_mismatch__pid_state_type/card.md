### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: `static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero`. Slice 3 wave W6.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair. Accept: the state type matches the configuration type. Refuse: it is a state of another quantity.
