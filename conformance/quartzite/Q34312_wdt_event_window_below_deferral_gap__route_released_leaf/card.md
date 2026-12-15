### Q34312 wdt_event_window_below_deferral_gap
Status: current

Rule: Q34312 wdt_event_window_below_deferral_gap. Construct under test: an event-released `leaf` bounded by its route period (21.4). Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the window covers the route period. Refuse: the window is below it.
