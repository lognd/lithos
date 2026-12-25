+++
id = "01MAP55HT5HVV6SMEH85SNQ6GD"
title = "One million random functions a night agree on all three processors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:35Z"
updated = "2026-12-25T08:30:35Z"
idempotency_key = "plan-1-0-B-131"
aliases = ["plan B-131"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/tests/random.rs", "creates:crates/quartzite/quartzite-emit/tests/cc.rs"]
scope = [".github/workflows/nightly.yml", "crates/quartzite/quartzite-native/tests/random.rs", "crates/quartzite/quartzite-emit/tests/cc.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z40PGA5CFA523ERQRGM8"

[[links]]
kind = "blocked-by"
target = "01MAP516AWXEV2DWQZN6SN08YH"

[[links]]
kind = "blocked-by"
target = "01MAP51WM95QK0NYXYKK40TB6W"

[[links]]
kind = "blocked-by"
target = "01MAP51XX5J3S1MB5TNVCJWKGD"

[[links]]
kind = "blocked-by"
target = "01MAP5247YYH3N8T5PG1226FH1"

[[links]]
kind = "blocked-by"
target = "01MAP526QFM5HCCGMSJY4QQ1KC"

[[links]]
kind = "blocked-by"
target = "01MAP53X42G34AJN4BCGV8PVHS"

[[links]]
kind = "blocked-by"
target = "01MAP53YX45EMT9A4VA16XCJR7"

[[links]]
kind = "blocked-by"
target = "01MAP546NSXC14G7SBEG9JYQX6"

[[links]]
kind = "blocked-by"
target = "01MAP54FA0VHAHR41N1GG1E3EK"

[[acceptance]]
text = "The night job shares a million functions over its machines: interpreter, C oracle and emulator agree for Cortex-M4F, Cortex-M0+ and AVR, and QEMU for 10,000 of each. Ten faults, one in each group of operations, are each found within 100,000 functions; a failure is kept shrunk with its seed."
bound = false
+++

Part of: The back end is frozen with nothing left over.

Rules: 29.5.1; lithos 14.6.

Red test: quartzite-native::random::each_planted_fault_is_found.

Exit criterion X5. Each night starts where the last one ended; a change of a back end sets the count to 0. Plant a wrong flag, a missing extension, a wrong half of a pair, a lost carry, a wrong offset, a turned branch. Count each operation.
