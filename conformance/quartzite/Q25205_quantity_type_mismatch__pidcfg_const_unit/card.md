### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: `const cfg: PidCfg<..> = PidCfg(kp: 0.8[V/A], ..)`. Slice 3 wave W6.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair. Accept: each field has the unit of the configuration. Refuse: `kp` carries another unit.
