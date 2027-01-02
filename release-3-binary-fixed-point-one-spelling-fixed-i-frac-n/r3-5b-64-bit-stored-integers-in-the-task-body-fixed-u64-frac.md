+++
id = "01MBB6YP2PZ7ZP2EZ52N51ZEAH"
title = "R3-5b 64-bit stored integers in the task body: fixed<u64, frac: 64> state, compare and add past i32"
type = "task"
category = "todo"
priority = "medium"
parent = "01MANY4BR1KPYK5MS8T34NXADV"
reporter = "logandapp"
created = "2027-01-02T12:45:50Z"
updated = "2027-01-02T12:45:50Z"
idempotency_key = "r3-5b-task-64bit"

[[acceptance]]
text = "a task state of fixed<u64, frac: 64> is read, and compare and add of fixed<u32|i64|u64> in a task and compare in a fn give the results of quartzite 8.1.1"
bound = false
+++

Follow-up of ~BKPM9EC. A fn reads fixed<u32|i64|u64, frac: n> with exact 8.1.1 intervals. A task state reads u32 and i64 reprs only as a stored value; the body computes in 32 bits so arithmetic past i32 stays not built, and a u64 state stays not built (Num is i64).
