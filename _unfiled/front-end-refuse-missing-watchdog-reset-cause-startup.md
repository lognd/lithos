+++
id = "01M9QYFE1WJTKZK44DBX8K71R6"
title = "front end: refuse missing watchdog, reset-cause, startup-identity decisions and waiver ceiling; located plain-words refusals"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-13T14:56:26Z"
updated = "2026-12-25T06:37:58Z"
labels = ["creates:crates/quartzite/qz/tests/decisions.rs"]
scope = ["crates/quartzite/quartzite-mid/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "docs/spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md", "crates/quartzite/quartzite-front/src/**", "crates/quartzite/quartzite-front/tests/items.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/qz/src/**", "crates/quartzite/qz/tests/decisions.rs", "crates/quartzite/qz/tests/source.rs"]

[[acceptance]]
text = "given Blinky with no supervise, no let cause, no startup.identity, or one waiver over the ceiling, when built from source, then it is refused with Q37202, Q37203, Q07216 or R26344 at the construct's span"
bound = true

[[acceptance]]
text = "given a source with a construct outside the subset, when checked, then the refusal carries file, line and column and a plain-words sentence; a missing ; is R10201 at the place the ; belongs"
bound = true

[[acceptance]]
text = "given the policy and supervise sweep, when a std entry is relaxed unwaived, a deleted entry or unknown key is written, a waiver lacks because/expires, or a task has no leaf or two, then the spec code or a located refusal results"
bound = true
+++

From the r5 newbie audit: silent accepts of missing decisions and unlocated one-token Unsupported refusals.
