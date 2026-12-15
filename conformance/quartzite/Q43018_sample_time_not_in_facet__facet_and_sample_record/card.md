### Q43018 sample_time_not_in_facet
Status: current

Rule: Q43018 sample_time_not_in_facet. Construct under test: the `sample` record agrees with the facet `adc.t_sample_options` (N14-Q288). Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the two lists are equal. Refuse: the facet offers a time the record does not.
