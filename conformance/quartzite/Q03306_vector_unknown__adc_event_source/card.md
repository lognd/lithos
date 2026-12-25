### Q03306 vector_unknown
Status: current

Rule: Q03306 vector_unknown. Construct under test: `adc1.eos -> run current(..) deadline 40us budget 18us`. Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair. Accept: the source is the `eos` generator of the claimed converter. Refuse: the event name does not exist.
