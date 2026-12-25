+++
id = "01MAJMBHM1T497FAWCMKQ2J1FQ"
title = "quartzite storage keyword state becomes static (release 1 row B4)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-23T23:39:03Z"
updated = "2026-12-25T06:48:39Z"
scope = ["quartzite", "conformance/cuprite/**", "conformance/lithos/**", "conformance/quartzite/**", "crates/lithos/**", "crates/quartzite/**", "crates/regolith/**", "design/caps/**", "docs/spec/**", "examples/**", "tools/grammar/**", "README.md"]

[[acceptance]]
text = "quartzite storage keyword is `static`; old `state` storage form refused with a coded diagnostic; galena `state` unchanged; corpus and spec respelled"
bound = true
+++

Release 1 row B4: static replaces the quartzite storage keyword state. Old form refused as Q20322 storage_keyword_state.
