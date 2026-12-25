+++
id = "01M9P8QQVDZ2QEKX0GNX8GTAFB"
title = "regolith-time: Instant, Ticks, clock kinds, ClockTree, events, windows, waveform records (T31a, IC-TIME)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-12T23:17:15Z"
updated = "2026-12-25T06:33:56Z"
idempotency_key = "t31a-regolith-time"
scope = ["crates/regolith/regolith-time/**"]

[[acceptance]]
text = "cargo test -p regolith-time passes: Ticks serial-number wrap property and R25216 epoch_mismatch unit exit"
bound = true
+++
