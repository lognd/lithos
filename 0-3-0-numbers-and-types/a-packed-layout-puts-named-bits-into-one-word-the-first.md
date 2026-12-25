+++
id = "01MAP51Z5X82673NEMCDTFXK2V"
title = "A packed layout puts named bits into one word, the first field lowest"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:38Z"
updated = "2026-12-25T08:28:38Z"
idempotency_key = "plan-1-0-N-071"
aliases = ["plan N-071"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-mid/tests/layouts.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "conformance/quartzite/Q21301_layout_packed_not_byte_multiple/**", "crates/quartzite/quartzite-mid/tests/layouts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51XB41K4HZEVJ8VG65P13"

[[links]]
kind = "blocked-by"
target = "01MAP51XKYK61NYXQFVRPJPMNS"

[[acceptance]]
text = "`layout Status: u8 { low: bool, mode: Mode, _: u5 }` is read, `Status(low: true, mode: .armed).bits()` is 3, one field is written without touching the others, widths that do not add up to 8 are refused with their own code (N-Q5), and a layout of 4 bits inside a byte layout is Q21301."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 4.1.

Red test: quartzite-mid::layouts::packed_fields_have_their_bits.

Codes: Q21301.

Rulings: N-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

decl.rs reads `layout <name> { .. }` only; a layout with a word, `: u8`, is exit 3 at the colon. A packed layout of `bool` is also the word of status flags in 1.0 (N-Q15).
