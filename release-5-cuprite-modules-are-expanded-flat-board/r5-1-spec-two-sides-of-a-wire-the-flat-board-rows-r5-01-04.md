+++
id = "01MANV4DC6EEQ8DH3Z8R5NNEBY"
title = "R5-1 spec: two sides of a wire, the flat board (rows R5-01..04, codes C53133 C53136 to C53141, 33 cases)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:12Z"
updated = "2026-12-31T16:38:32Z"
idempotency_key = "designer-r5-1"
labels = ["designer-r5", "standalone", "creates:conformance/cuprite/C50101_*/**", "creates:conformance/cuprite/C50201_*/**", "creates:conformance/cuprite/C50302_*/**", "creates:conformance/cuprite/C50401_*/**", "creates:conformance/cuprite/C50402_*/**", "creates:conformance/cuprite/C51002_*/**", "creates:conformance/cuprite/C53117_*/**", "creates:conformance/cuprite/C531[34]*/**", "creates:conformance/cuprite/R20201_*/**"]
scope = ["docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_3a_grammar.md", "docs/spec/cuprite/7_5_erc_obligations.md", "docs/spec/cuprite/7_7_reference_layer.md", "docs/spec/cuprite/7_16_views.md", "docs/spec/cuprite/7_18_diagnostics.md", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/GLOSSARY.md", "docs/spec/lithos/registry/keywords.tsv", "docs/spec/lithos/03_syntax/keywords.md", "crates/cuprite/cuprite-board/tests/corpus.rs", "conformance/cuprite/C50101_*/**", "conformance/cuprite/C50201_*/**", "conformance/cuprite/C50302_*/**", "conformance/cuprite/C50401_*/**", "conformance/cuprite/C50402_*/**", "conformance/cuprite/C51002_*/**", "conformance/cuprite/C53117_*/**", "conformance/cuprite/C531[34]*/**", "conformance/cuprite/R20201_*/**"]

[[acceptance]]
text = "hunks_r5.py apply <root> 1, rows_r5.py apply <root> and tools/keywords_check.py docs/spec --write ran on the tree; the spec gates and the grammar gate pass"
bound = true

[[acceptance]]
text = "the 32 case directories of RELEASE_5r/conformance (the package says 33 and holds 32) stand under conformance/cuprite; the stanza lint and the corpus tests of cuprite-board and regolith-syntax pass"
bound = true
+++

Text and cases only. The hunks W5 to W8 and W33 wait for R5-4. 17 cases have a code that cup raises already: hunk W32 puts them on NOT_RUN, and each ticket below takes its own out. Red test: none, the gates.

Standalone: Release 5 of the designer: cuprite modules are expanded
