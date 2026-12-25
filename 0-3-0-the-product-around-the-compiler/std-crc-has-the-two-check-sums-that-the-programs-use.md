+++
id = "01MAP52RP5ZRKKPS0FAZV98GFN"
title = "`std.crc` has the two check sums that the programs use"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:04Z"
updated = "2026-12-25T08:29:04Z"
idempotency_key = "plan-1-0-D-182"
aliases = ["plan D-182"]
labels = ["1.0", "area-d", "creates:packages/std.crc/**", "creates:tools/std_reference.py"]
scope = ["packages/std.crc/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[acceptance]]
text = "`crc8(data, poly: 0xD5, init: 0)` and `crc8(data, poly: 0x31, init: 0xFF)` give 0xBC and 0xF7 for the text 123456789, `crc16_modbus` gives 0x4B37. 10,000 random messages equal a reference that works bit by bit."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: quartzite 3.1.

Red test: packages/std.crc/tests/crc.qz.

Receiver frames (0xD5), air sensor (0x31), Modbus and flight log (CRC-16). A table of 16 entries is fast enough and small; no table of 256. I computed the three values with a bit by bit program.
