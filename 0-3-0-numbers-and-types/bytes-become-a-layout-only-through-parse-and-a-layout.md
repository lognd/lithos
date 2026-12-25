+++
id = "01MAP534A8TRYWE4JQJRNZ4E8Q"
title = "Bytes become a layout only through `parse`, and a layout becomes bytes through `bytes`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:16Z"
updated = "2026-12-25T08:29:16Z"
idempotency_key = "plan-1-0-N-074"
aliases = ["plan N-074"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-mid/src/body/parse.rs", "creates:crates/quartzite/quartzite-mid/tests/layouts.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/parse.rs", "crates/quartzite/quartzite-mid/tests/layouts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51Z5X82673NEMCDTFXK2V"

[[links]]
kind = "blocked-by"
target = "01MAP520B0BTWTZRKNY3KM6JG6"

[[links]]
kind = "blocked-by"
target = "01MAP52MB1ZNJ30PP90FXDECS5"

[[links]]
kind = "blocked-by"
target = "01MAP52YEQNSM1791V80JY6F84"

[[links]]
kind = "blocked-by"
target = "01MAP52YQM9FQCC6KZVVVS7VSV"

[[acceptance]]
text = "`frame.parse(ImuBurst)` of 12 big-endian bytes gives six `i16`, a short slice or a wrong enum pattern gives `Malformed`, and `s.bytes()` parsed again is `s` for 10,000 random values; a field of unparsed bytes cannot be read."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 4.1; 26.3.

Red test: quartzite-mid::layouts::parse_and_bytes_are_inverse.

Rulings: N-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Fixed size only: the length is known, so one length test covers the whole frame. The checksum is a function over a slice, before `parse`.
