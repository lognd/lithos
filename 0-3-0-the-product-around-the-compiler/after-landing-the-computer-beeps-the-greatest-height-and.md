+++
id = "01MAP53FPVK69RCM4XP1HHKNTS"
title = "After landing the computer beeps the greatest height and hands out its log"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:28Z"
updated = "2026-12-25T08:46:00Z"
idempotency_key = "plan-1-0-D-135"
aliases = ["plan D-135"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/apogee_parts.rs"]
scope = ["examples/apogee_fc/firmware/**", "crates/quartzite/qz/tests/apogee_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP52SHKQC2F9JZHX90ASC2N"

[[links]]
kind = "blocked-by"
target = "01MAP535G7WXH1S2N1KBRDZVBE"

[[links]]
kind = "blocked-by"
target = "01MAP5X3MJ31ZX6NW42TE60GYM"

[[acceptance]]
text = "The buzzer gives the height digit by digit every 10 s. On the serial port `log` sends the records as lines and `erase` clears them, on the pad only. The test sends both words and reads the answers."
bound = false
+++

Part of: apogee_fc finds the top of its flight and fires each channel once.

Rules: quartzite 19.1.

Red test: qz::apogee_parts::the_log_comes_back_as_lines.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).
