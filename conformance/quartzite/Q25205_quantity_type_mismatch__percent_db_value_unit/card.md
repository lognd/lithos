### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: values written `88%` and `20dB`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Reading the construct landed with wave W1; the pair is still to be written. Accept: `max: 88%` and `alias_margin: 20dB` are read. Refuse: the two values are exchanged.
