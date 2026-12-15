### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: `layout DqRef { id:, iq: }`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Reading the construct landed with wave W1; the pair is still to be written. Accept: each constructor field has the layout quantity. Refuse: one field has another.
