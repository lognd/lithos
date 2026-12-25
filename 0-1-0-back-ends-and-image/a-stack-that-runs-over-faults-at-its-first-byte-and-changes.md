+++
id = "01MAP507EWCXAYZ811C9CD2REG"
title = "A stack that runs over faults at its first byte and changes no data"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:41Z"
updated = "2026-12-25T08:27:41Z"
idempotency_key = "plan-1-0-B-095"
aliases = ["plan B-095"]
labels = ["1.0", "area-b", "creates:crates/quartzite/qz/tests/stack.rs"]
scope = ["crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/quartzite-mid/src/types.rs", "examples/*/pkgs/lib.st/stm32g474.qzf", "crates/quartzite/qz/tests/stack.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5YDW0F63BNQ6N24FVVC"

[[acceptance]]
text = "`stack: 4KiB` states a size; the linker puts the stack at the lowest addresses of the RAM, with nothing below. A run of an example that starts with 40 bytes of stack left ends in the panic path, and every byte of data is as before. No MPU region is taken, and `stack_guard` leaves the list of checks not run."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 24.3; 20.4.

Red test: qz::stack::a_stack_that_runs_over_changes_no_data.

Rulings: B-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Today `board.sram1[0x7000..0x8000]` lies above `.bss`, so a deeper stack writes over data unseen. The linker can already put data above a fixed stack. The G474 has no memory just below 0x20000000: show it once on the board. AVR: bound only.
