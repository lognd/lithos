### Q34309 wdt_kick_window_early
Status: current

Rule: Q34309 wdt_kick_window_early. Construct under test: `supervise` with `window 50%` on a windowed watchdog. Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair. Accept: every kick falls inside the window. Refuse: a kick can arrive before the window opens.
