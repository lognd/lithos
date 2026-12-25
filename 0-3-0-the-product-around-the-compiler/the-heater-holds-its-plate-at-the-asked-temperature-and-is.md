+++
id = "01MAP52SV69PH9CW67WZRZBNJB"
title = "The heater holds its plate at the asked temperature and is off when its probe cannot be believed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:05Z"
updated = "2026-12-25T08:29:05Z"
idempotency_key = "plan-1-0-D-141"
aliases = ["plan D-141"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/grow_parts.rs"]
scope = ["examples/grow_node/firmware/**", "crates/quartzite/qz/tests/grow_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP52EX1PKXJXE9B3T1D5HDC"

[[links]]
kind = "blocked-by"
target = "01MAP52JW79930VQ14HJBEX0RG"

[[links]]
kind = "blocked-by"
target = "01MAP52K5ECVZW3VWHQ9VNDGXR"

[[links]]
kind = "blocked-by"
target = "01MAP52MMCMR1GWHXJPS8E10ST"

[[acceptance]]
text = "The thermistor gives a temperature in degC with its bound, and a PID sets the duty of the heater. Above 80 degC, or with an open or shorted probe, the duty is 0 from the next release on until a reset. A table test covers the probe from -20 to 120 degC."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: quartzite 7.1, 12.2; lithos 4.12.

Red test: qz::grow_parts::a_broken_probe_switches_the_heater_off.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Today the temperature is the voltage of the divider, the PID value is computed and thrown away, and a thermostat with three branches sets the duty.
