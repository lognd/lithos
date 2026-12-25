+++
id = "01MAP52RD3Z2S22DGFT9BNJFKW"
title = "Height and speed come from the barometer and the accelerometer together"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:04Z"
updated = "2026-12-25T08:45:53Z"
idempotency_key = "plan-1-0-D-131"
aliases = ["plan D-131"]
labels = ["1.0", "area-d", "creates:tools/flight_reference.py"]
scope = ["examples/apogee_fc/firmware/**", "tools/flight_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP5259DM6KM5Q45DNTQ36F6"

[[links]]
kind = "blocked-by"
target = "01MAP52K5ECVZW3VWHQ9VNDGXR"

[[links]]
kind = "blocked-by"
target = "01MAP5X0D1GXD63QNE19NW8KWX"

[[links]]
kind = "blocked-by"
target = "01MAP5X202WW460AGXGVFG5GXA"

[[acceptance]]
text = "A function takes pressure and acceleration at 100 Hz and gives height in metres and speed in metres a second. On a computed flight with the noise of both parts it stays within 5 m and 3 m/s after burnout. A pressure pulse of 500 Pa for 0.2 s near the speed of sound moves the height by less than 10 m."
bound = false
+++

Part of: apogee_fc finds the top of its flight and fires each channel once.

Rules: quartzite 12.3, 28.3.

Red test: examples/apogee_fc/firmware/tests/height.qz.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Height from pressure by a table of the standard atmosphere, 0 to 11 km. Today the layout holds decimetres in plain integers, and nothing writes it.
