+++
id = "01M9QJBVQ2BPE1GNK3X6W2PZXF"
title = "Slice 2 WP-F1: carry acceptance into FactBase, resolve_use, bind_board"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-13T11:24:46Z"
updated = "2026-12-25T06:37:06Z"
labels = ["creates:crates/quartzite/quartzite-front/tests/board.rs"]
scope = ["crates/regolith/regolith-tir/**", "crates/quartzite/quartzite-front/src/board/**", "crates/quartzite/quartzite-front/tests/board.rs", "crates/quartzite/quartzite-front/Cargo.toml", "crates/quartzite/quartzite-front/tests/freeze.rs", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "Cargo.lock", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "Given IC-TIR and the kernel carry codes, when FactBase::load is given a carry that fails acceptance, then it returns that carry's R008xx diagnostic before stage 1 (row 81)"
bound = true

[[acceptance]]
text = "Given the sealed sensor_board rev b carry and the g4 facts, when bind_board binds alias board, then board.led is u2.pa5 on gpioa bit 5, gpio.out, active high, safe low (row 82)"
bound = true
+++

WP-F1 of docs/notes/slice2_plan.md section 8. Rows 81, 82.
