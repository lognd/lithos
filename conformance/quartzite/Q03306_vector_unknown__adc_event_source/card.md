### Q03306 vector_unknown
Status: current

Rule: Q03306 vector_unknown. Construct under test: `adc1.eos -> run current(..) deadline 40us budget 18us`. Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the source is the `eos` generator of the taken converter. Refuse: the event name does not exist.
