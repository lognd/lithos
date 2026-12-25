+++
id = "01M9Q7FENSC9HGXG5B5ST200V7"
title = "Slice 1 scaffold: quartzite toolchain crates as IC-LIR/IC-OBJ stubs, corpus home and case runner stub"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T08:14:30Z"
updated = "2026-12-25T06:36:32Z"
labels = ["creates:crates/quartzite/**", "creates:conformance/quartzite/_toolchain/**", "creates:docs/spec_review/ST200V7/**"]
scope = ["crates/**", "conformance/**", "Cargo.*", "design/**", "docs/spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "docs/README.md", "docs/notes/**", "docs/spec_review/ST200V7/**", "deny.toml", "typos.toml", "docs/spec/CODES.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/08_stage_8.md"]

[[acceptance]]
text = "Given the stubs, when cargo build, clippy and the existing tests run on the pinned toolchain, then all pass"
bound = true

[[acceptance]]
text = "Given IC-LIR and IC-OBJ, when the stub crates are read, then every pub name of both blocks exists with its fields and signature"
bound = true

[[acceptance]]
text = "Given the slice 1 rows 1 to 35, when tests are written, then each selector's file compiles against the stubs"
bound = true

[[acceptance]]
text = "Given the gaps the slice 1 test writers marked, when quartzite 29.5 is read, then each is decided by a row N14-Q235 to N14-Q239 or N14-L409 and the tests and corpus agree with it"
bound = true
+++

Stub crates for slice 1 of docs/notes/test_plan_v0.md (quartzite-lir, -mc, -obj, -native, -link, -rt, -emu, qz lib, quartzite-emit stage 9) with the public signatures of lithos 14.4 IC-LIR and IC-OBJ as todo!() bodies; corpus home conformance/quartzite/_toolchain/ with the case forms of quartzite 29.5.7 and a runner stub. No behaviour, no tests. Left open for the test writers of rows 1 to 35.
