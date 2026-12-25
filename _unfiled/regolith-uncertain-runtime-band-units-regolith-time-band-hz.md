+++
id = "01M9PC9H83HD4G4BWW64DZ5DDC"
title = "regolith-uncertain runtime band units; regolith-time Band<Hz> and N14-L262 shapes (IC-BAND, IC-TIME)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-13T00:19:24Z"
updated = "2026-12-25T06:34:47Z"
idempotency_key = "band-units-time-hz-2026-12-12"
scope = ["crates/regolith/regolith-uncertain/**", "crates/regolith/regolith-time/**"]

[[acceptance]]
text = "Band carries a runtime dimension; add/sub/max/min/narrows_ok refuse unequal dimensions (R25301 kind_mismatch, R25314 angle_exponent_mismatch); mul/div/apply compose dimensions; tests pass"
bound = true

[[acceptance]]
text = "regolith-time: ClockSource frequency is Band<Hz>; before takes counter width; Event, Window, Mask, Hold, Waveform per IC-TIME (N14-L262); tests pass"
bound = true
+++
