### Q43018 sample_time_not_in_facet
Status: current

Rule: Q43018 sample_time_not_in_facet. Construct under test: `adc2.take(continuous, sample_time:)`. Slice 3 wave W5.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the sample time is one of the `sample` record. Refuse: it is not.
