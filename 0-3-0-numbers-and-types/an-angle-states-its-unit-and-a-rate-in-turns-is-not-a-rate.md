+++
id = "01MAP52F612B3NGV75112FA3G7"
title = "An angle states its unit, and a rate in turns is not a rate in radians"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:54Z"
updated = "2026-12-25T08:28:54Z"
idempotency_key = "plan-1-0-N-051"
aliases = ["plan N-051"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/kind.rs"]
scope = ["conformance/lithos/R20103_angle_untyped/**", "conformance/lithos/R25314_angle_exponent_mismatch/**", "crates/quartzite/quartzite-front/src/typer/kind.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP50VZ4MC5NCHJV4KJZZR3D"

[[acceptance]]
text = "A gyro rate is held as `[rad/s]<fixed<i16, frac: 8>>`, `.to(.., .round)` turns `rpm` into it with one rounding, `rad/s` where `Hz` is wanted is R25314, and a bare `rot2` is R20103 and offers `rot2<u16>`."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: 7.1; lithos 4.3.

Red test: conformance/lithos/R25314_angle_exponent_mismatch.

Codes: R20103 R25314.

The factor 2*pi/60 is not rational: it enters only through the written rounding of the `.to` (N14-Q295).
