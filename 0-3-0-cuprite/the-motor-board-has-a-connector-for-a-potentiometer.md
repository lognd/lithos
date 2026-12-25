+++
id = "01MAP530RFDD55EW8CDQSNWH75"
title = "The motor board has a connector for a potentiometer"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:12Z"
updated = "2026-12-25T08:29:12Z"
idempotency_key = "plan-1-0-U-064"
aliases = ["plan U-064"]
labels = ["1.0", "area-u"]
scope = ["examples/bldc_esc/board/**", "examples/bldc_esc/pkgs/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5137GNVZY5MQQQ0CREYX6"

[[acceptance]]
text = "A connector with three positions gives 3.3 V, the wiper on a free pin of the converter, and ground; a wire that breaks reads as zero by a pull down; `cup check` prints `open: 0` as before."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: U-Q7.

Red test: cup check examples/bldc_esc.

Ruling D-Q9: a knob sets the torque (D-115).
