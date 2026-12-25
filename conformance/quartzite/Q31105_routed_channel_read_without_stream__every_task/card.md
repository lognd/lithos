### Q31105 routed_channel_read_without_stream
Status: current

Rule: Q31105 routed_channel_read_without_stream. Construct under test: a read of a triggered claim's channel from a task that no `eos` or `eoc` arrow releases (12.1, N14-Q290; D11). Refuse: an `every` task reads the channel. Accept: the task is released by the claim's `eos`.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair.
