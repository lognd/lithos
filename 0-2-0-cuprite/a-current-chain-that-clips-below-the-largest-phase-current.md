+++
id = "01MAP5109QTWSPF8838XFXGTFZ"
title = "A current chain that clips below the largest phase current is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:06Z"
updated = "2026-12-25T08:28:06Z"
idempotency_key = "plan-1-0-U-095"
aliases = ["plan U-095"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/chain.rs", "crates/cuprite/cuprite-board/src/transfer.rs", "conformance/cuprite/C53707_sense_range/**", "conformance/cuprite/C50601*/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50X2R4PTY3B9600NG936X"

[[acceptance]]
text = "esc_a at gain 20 reads up to 70 A and passes with its limit of 30 A plus 7 A of ripple; gain 40 reads 35 A and is C53707 with both numbers; two bridges use their own limits; a bridge without a `phase_limit` line leaves an open row."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.5 H3; 7.3 CU-B6.

Red test: conformance/cuprite/C53707_sense_range.

Codes: C53707.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Ripple = V_bus / (8 L f_pwm) with 30 V, 27 uH and 20 kHz = 6.95 A. The four phase_limit stubs of C50601 (gain error, no chain, sense error, two bridges) become full here or go.
