+++
id = "01MAP52K5ECVZW3VWHQ9VNDGXR"
title = "`std.tables.interp` reads between the points of a table and gives none outside it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:28:58Z"
updated = "2026-12-25T08:28:58Z"
idempotency_key = "plan-1-0-D-181"
aliases = ["plan D-181"]
labels = ["1.0", "area-d", "creates:packages/std.tables/**", "creates:tools/std_reference.py"]
scope = ["packages/std.tables/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[acceptance]]
text = "For each input of a 16-bit type the result equals the exact line between the two points, rounded once to nearest. A table whose first column does not rise, or whose columns differ in length, stops the build at the call. Outside the ends the result is none."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: quartzite 14.0.

Red test: packages/std.tables/tests/interp.qz.

`interp<X, Y>(xs: []X, ys: []Y, x: X) -> ?Y`. Height from pressure (apogee_fc), temperature from a thermistor (grow_node), speed from the way left (winder). Divide by the width of the piece at build time: the slopes are constants.
