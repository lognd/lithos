+++
id = "01M9P70QDW2MP32J8MFWV53ZHP"
title = "regolith-num: public CN to_canonical/from_canonical; regolith-hash drops Debug parsing"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-12T22:47:13Z"
updated = "2026-12-12T22:50:40Z"
idempotency_key = "regolith-num-cn-api"
scope = ["crates/regolith/regolith-num", "crates/regolith/regolith-hash"]

[[acceptance]]
text = "Exact::to_canonical/from_canonical per IC-NUM 4.10; regolith-hash uses them, no Debug parsing; spec vectors reproduce"
bound = true
+++
