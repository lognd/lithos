+++
id = "01MAP54FKFTT50CKKKRZ9CDGPJ"
title = "`lithos flash` writes an Arduino Uno and an ATmega32U4 board through their own boot loaders"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:30:00Z"
updated = "2026-12-25T08:30:00Z"
idempotency_key = "plan-1-0-D-045"
aliases = ["plan D-045"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/flash.rs", "creates:crates/lithos/lithos-cli/tests/flash_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/flash.rs", "crates/lithos/lithos-cli/tests/flash_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZZWXAZQNV1ATR29XYDBD"

[[links]]
kind = "blocked-by"
target = "01MAP50ZF4Y3CGVG4NAG07H522"

[[links]]
kind = "blocked-by"
target = "01MAP54D5B8TQ3VG57K6208KNX"

[[acceptance]]
text = "Against a scripted loader on a pseudo terminal the pages of uno_button arrive and are read back; a port that stays silent ends after 3 s with the sentence of the table. For the ATmega32U4 it asks for a press of reset and takes the port that appears then."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: lithos-cli::flash_verb::an_uno_is_written_through_its_loader.

Rulings: D-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Opening the port resets an Uno. The usual call of the 32U4 loader, 1200 baud, needs USB code in the program that runs, and 1.0 has none. The loader of the Uno clears the reset flags before the program starts: area H has to know.
