### Q43005 linear_value_used_twice
Status: current

Rule: Q43005 linear_value_used_twice. Construct under test: `std.pwm3(a, b, c, max: 88%)`. Slice 3 wave W2.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair. Accept: the three channel handles are distinct. Refuse: one handle is passed twice.
