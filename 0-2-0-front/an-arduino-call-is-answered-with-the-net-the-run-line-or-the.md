+++
id = "01MAP51C9MPXBGWA5KN2DKGPQV"
title = "An Arduino call is answered with the net, the run line or the port that does its work"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:19Z"
updated = "2026-12-25T08:28:19Z"
idempotency_key = "plan-1-0-F-074"
aliases = ["plan F-074"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv", "creates:crates/quartzite/qz/tests/first_mistakes/answers.txt"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "docs/spec/lithos/registry/spellings.tsv", "crates/quartzite/qz/tests/first_mistakes/answers.txt"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1361KQ44HX3YY6F814T"

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "`digitalWrite`, `digitalRead`, `analogRead`, `analogWrite`, `pinMode`, `delay`, `millis`, `Serial.print`, `print` and `setup`/`loop` each give one message that names the construct and shows one line; a function of the program with such a name wins."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: quartzite first programs (Arduino table).

Red test: qz::first_mistakes::the_calls_of_arduino_are_answered.

The table of the first programs page has the pairs. The rows are read only for a call whose name nothing declares.
