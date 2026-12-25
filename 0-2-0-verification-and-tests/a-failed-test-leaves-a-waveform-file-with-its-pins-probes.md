+++
id = "01MAP5195Q7NV8DBXXJ3EHBGYY"
title = "A failed test leaves a waveform file with its pins, probes and model quantities"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:15Z"
updated = "2026-12-25T08:28:15Z"
idempotency_key = "plan-1-0-V-031"
aliases = ["plan V-031"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/waveform.rs", "creates:crates/quartzite/qz/tests/waveform.rs"]
scope = ["crates/quartzite/qz/src/runner.rs", "docs/using_qz.md", "crates/quartzite/qz/src/waveform.rs", "crates/quartzite/qz/tests/waveform.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZX2KF9G2E001FB3V1BHP"

[[acceptance]]
text = "A failed test writes `.lithos/run/<program>/<test>.vcd`, and `--wave` writes it for a passed one. Two runs give equal bytes, and a small reader of the VCD format in the test finds every probe of the test with its edges at the right time."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 28.3.

Red test: qz::waveform::a_failed_test_writes_the_same_waveform_twice.

Analogue values are `real` variables. Over 50 MB keep the last part of the run and say so in the result. All file writes go through lithos-io (layer rule R-c of lithos 14.2).
