### Q03301 route_none
Status: current

Rule: Q03301 route_none. Construct under test: `adc1.take(trigger: tim1.update, ..)` read from the `routes` rows (N14-Q288). Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the part has the route row and the selector codes are written. Refuse: the part has no row from that event to that input.
