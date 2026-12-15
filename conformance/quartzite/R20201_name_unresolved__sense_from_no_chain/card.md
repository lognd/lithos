### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: `adc.ch(n).sense(from: board.<chain>, bandwidth:, alias_margin:)` (N14-Q286). Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the chain is in the structural fields of the sense chain carry. Refuse: `from:` names no chain.
