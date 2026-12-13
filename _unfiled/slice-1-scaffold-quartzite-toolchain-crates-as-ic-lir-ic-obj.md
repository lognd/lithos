+++
id = "01M9Q7FENSC9HGXG5B5ST200V7"
title = "Slice 1 scaffold: quartzite toolchain crates as IC-LIR/IC-OBJ stubs, corpus home and case runner stub"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-13T08:14:30Z"
updated = "2026-12-13T08:14:35Z"
labels = ["creates:crates/quartzite/**", "creates:conformance/quartzite/_toolchain/**"]
scope = ["crates/**", "conformance/**", "Cargo.*", "design/**"]

[[acceptance]]
text = "Given the stubs, when cargo build, clippy and the existing tests run on the pinned toolchain, then all pass"
bound = false

[[acceptance]]
text = "Given IC-LIR and IC-OBJ, when the stub crates are read, then every pub name of both blocks exists with its fields and signature"
bound = false

[[acceptance]]
text = "Given the slice 1 rows 1 to 35, when tests are written, then each selector's file compiles against the stubs"
bound = false
+++

Stub crates for slice 1 of docs/notes/test_plan_v0.md (quartzite-lir, -mc, -obj, -native, -link, -rt, -emu, qz lib, quartzite-emit stage 9) with the public signatures of lithos 14.4 IC-LIR and IC-OBJ as todo!() bodies; corpus home conformance/quartzite/_toolchain/ with the case forms of quartzite 29.5.7 and a runner stub. No behaviour, no tests. Left open for the test writers of rows 1 to 35.
