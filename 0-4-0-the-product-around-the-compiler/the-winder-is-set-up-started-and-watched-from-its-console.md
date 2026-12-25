+++
id = "01MAP54C5X55KSRVH9XV33K9W9"
title = "The winder is set up, started and watched from its console"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:57Z"
updated = "2026-12-25T08:46:11Z"
idempotency_key = "plan-1-0-D-155"
aliases = ["plan D-155"]
labels = ["1.0", "area-d", "creates:examples/winder/**", "creates:crates/quartzite/qz/tests/three_programs.rs"]
scope = ["examples/winder/**", "crates/quartzite/qz/tests/three_programs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52E1AYAWPTEBXEZKCVTKQ"

[[links]]
kind = "blocked-by"
target = "01MAP5462RNTR8R1ZFMP5T297H"

[[links]]
kind = "blocked-by"
target = "01MAP548RBFGBVGTZBSK9E9PBP"

[[links]]
kind = "blocked-by"
target = "01MAP5491RJA5JQ8QMH7J1JWAR"

[[links]]
kind = "blocked-by"
target = "01MAP54AZEKGR3517A6S3KSJ8G"

[[links]]
kind = "blocked-by"
target = "01MAP5X3MJ31ZX6NW42TE60GYM"

[[links]]
kind = "blocked-by"
target = "01MAP5XAADNG4T89A11XED7J2B"

[[links]]
kind = "blocked-by"
target = "01MAP5XCTA9ZYRET094PF0TRXK"

[[acceptance]]
text = "`turns 1200`, `wire 0.2`, `width 12.5`, `start`, `stop` and `show`. A value out of its range is answered with the range, an unknown word with the list. During a job only `stop` and `show` are taken. The last setup is there again after a loss of power."
bound = false
+++

Part of: Three new programs run on three other processors.

Rules: quartzite 19.1, 25.1.

Red test: qz::three_programs::a_job_is_run_from_the_console.

Rulings: D-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

The ATmega32U4 has USB of its own, which 1.0 cannot drive: the console is on USART1 with a 3.3 V or 5 V adapter.
