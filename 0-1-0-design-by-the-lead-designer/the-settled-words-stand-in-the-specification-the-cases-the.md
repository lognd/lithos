+++
id = "01MAP4YVM3MVRD1KRSZX6K3BZV"
title = "The settled words stand in the specification, the cases, the examples and the compiler"
type = "chore"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 5
parent = "01MAP4YRS8PHQYZXK6C5TFFD6S"
reporter = "logandapp"
created = "2026-12-25T08:26:56Z"
updated = "2026-12-25T10:45:51Z"
idempotency_key = "plan-1-0-L-009"
aliases = ["plan L-009"]
labels = ["1.0", "area-l"]
scope = ["docs/spec/**", "conformance/**", "examples/**", "tools/**", "crates/quartzite/**", "crates/regolith/regolith-syntax/**", "crates/regolith/regolith-diag/**", "docs/using_qz.md", "crates/cuprite/cuprite-front/src/waiver.rs", "design/usecases/quartzite.grmb", "README.md"]

[[links]]
kind = "blocked-by"
target = "01MANRGQ66708KYTSVZK3WK6KS"

[[links]]
kind = "blocked-by"
target = "01MANRGQMB7BRCR30M9BKPM9EC"

[[acceptance]]
text = "`board.usart1.claim(..)`, `panic(.name)`, `watchdog board.iwdg every d startup d { watch t; }` and `stops [..]` are what page, cases, examples and compiler read; the old words are answered with the new ones; the script changes nothing on a second run; the ten examples keep the bytes of their images, and all gates pass."
bound = false
+++

Rules: RULINGS, words.

Red test: respell_words.py --dry-run finds no old word.

Package RESPELL_1 with a script for the texts and a list for the crates. It comes right behind R3-3 and before Releases 5 and 7, whose packages are respelled with it. Three waves of readers chose the words.
