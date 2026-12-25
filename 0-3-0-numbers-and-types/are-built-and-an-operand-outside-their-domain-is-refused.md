+++
id = "01MAP51XB41K4HZEVJ8VG65P13"
title = "`<< >> & | ^ ~` are built, and an operand outside their domain is refused"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:36Z"
updated = "2026-12-25T08:28:36Z"
idempotency_key = "plan-1-0-N-036"
aliases = ["plan N-036"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/bits.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "conformance/lithos/R25414_operand_outside_domain*/**", "crates/quartzite/quartzite-front/src/typer/bits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP51VXXH3VP5Y2HFBSDK56A"

[[links]]
kind = "blocked-by"
target = "01MAP51WM95QK0NYXYKK40TB6W"

[[acceptance]]
text = "CRC-16/MODBUS written with `>>`, `^` and `&` gives 0x4B37 for the nine bytes `123456789` in the LIR interpreter and in the emulator; a count that may be negative, `&` on a signed value and `~` on an `i16` are R25414."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 3.1; 4.1.

Red test: quartzite-mid::fnlower::the_modbus_checksum.

Codes: R25414.

`x << n` is a product: its range decides 32 or 64 bits. LIR has the operations; thumb.rs refuses a shift by a register.
