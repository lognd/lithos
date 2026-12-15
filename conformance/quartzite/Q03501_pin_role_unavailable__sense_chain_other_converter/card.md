### Q03501 pin_role_unavailable
Status: current

Rule: Q03501 pin_role_unavailable. Construct under test: the `adc` stage of a sense chain fixes converter and channel (N14-Q286). Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the take uses the converter the chain ends at. Refuse: the chain ends at another converter.
