+++
id = "01MANVGM6GYTVBSM267P8MJS9G"
title = "R7-1 grammar, parser, formatter: catch stands wherever orelse stands, the 19th reserved word (row R7-01, 3 cases)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4C796FGBRSSRW640FYSH"
reporter = "logandapp"
created = "2026-12-25T05:41:52Z"
updated = "2026-12-25T12:43:54Z"
idempotency_key = "designer-r7-1"
labels = ["designer-r7", "standalone", "creates:conformance/lithos/R10102_reserved_word_as_name__catch/**", "creates:conformance/lithos/R10201_syntax_unexpected__catch_binding/**", "creates:conformance/lithos/R10201_syntax_unexpected__second_handler/**"]
scope = ["docs/spec/lithos/03_syntax/**", "docs/spec/lithos/registry/CANON.md", "docs/spec/lithos/registry/keywords.tsv", "docs/spec/lithos/01_overview/1_5_words_met_early.md", "docs/spec/lithos/04_regolith/**", "docs/spec/lithos/13_compiler/**", "docs/spec/quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/**", "docs/spec/GLOSSARY.md", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "tools/grammar/cst_checks.py", "tools/grammar/step6.py", "tools/grammar/check_grammar.py", "conformance/lithos/R10102_reserved_word_as_name/card.md", "crates/regolith/regolith-syntax/**", "conformance/lithos/R10102_reserved_word_as_name__catch/**", "conformance/lithos/R10201_syntax_unexpected__catch_binding/**", "conformance/lithos/R10201_syntax_unexpected__second_handler/**"]

[[acceptance]]
text = "hunks_r7.py apply <root> 1 and rows_r7.py apply <root> 1 ran on the tree; the spec gates, the grammar gate (208 seeds) and the tests under tools/grammar pass"
bound = true

[[acceptance]]
text = "catch stands beside orelse in KW, CONTINUE_WORDS, NOT_OPERAND and binop of regolith-syntax, and the semantic hash has a node catch (CANON K7); no recorded hash changes"
bound = true

[[acceptance]]
text = "the cases R10102_reserved_word_as_name__catch, R10201_syntax_unexpected__catch_binding and __second_handler pass on both sides, at the position that expect.toml names"
bound = true

[[acceptance]]
text = "lithos fmt treats a line with catch as the same line with orelse: after a closing brace, before a block, at the start of a continued line"
bound = true
+++

Rule: row R7-01, 15.5 Which word. The grammar has one handler in an expression and no block after |e|; the Rust parser takes both today, so two of the cases are red tests: R10201 at the second handler, R10201 at the brace. The new row of the tag table of CANON K7 is a change of the normaliser (U-D8): no text that parsed before gets another hash. Red tests: the three cases; catch_has_a_node_of_its_own in tests/semantic_hash.rs.

Standalone: Release 7 of the designer: orelse for an absence, catch for an error
