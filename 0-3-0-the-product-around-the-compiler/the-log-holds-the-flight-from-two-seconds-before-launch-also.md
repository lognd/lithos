+++
id = "01MAP535G7WXH1S2N1KBRDZVBE"
title = "The log holds the flight from two seconds before launch, also after a loss of power"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:17Z"
updated = "2026-12-25T08:45:58Z"
idempotency_key = "plan-1-0-D-134"
aliases = ["plan D-134"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/apogee_parts.rs"]
scope = ["examples/apogee_fc/firmware/**", "crates/quartzite/qz/tests/apogee_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEW94TKA5DH9WHZZ0FA8"

[[links]]
kind = "blocked-by"
target = "01MAP52E1AYAWPTEBXEZKCVTKQ"

[[links]]
kind = "blocked-by"
target = "01MAP52RP5ZRKKPS0FAZV98GFN"

[[links]]
kind = "blocked-by"
target = "01MAP52X0FA5TBD9EX474FY6ZJ"

[[links]]
kind = "blocked-by"
target = "01MAP52XWNEX8XQKMNJYBDQM7Q"

[[links]]
kind = "blocked-by"
target = "01MAP52ZA5C6H0GWWP29W1WRWV"

[[links]]
kind = "blocked-by"
target = "01MAP5X4WFPWEJZQS04PGVV8J4"

[[acceptance]]
text = "Records of 32 bytes with time, height, speed, phase and check sum go to the SPI flash; those of the two seconds before launch come from a ring in RAM. A power cut at any record loses at most that one. The flash is erased before launch, never in flight."
bound = false
+++

Part of: apogee_fc finds the top of its flight and fires each channel once.

Rules: quartzite 21.1, 25.

Red test: qz::apogee_parts::a_power_cut_loses_at_most_one_record.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

An erase takes up to 0.4 s, which is why it has to happen on the pad.
