+++
id = "01MAHS8NGS465YFGEKP4NHM7KR"
title = "type grammar: one optional ? after a prefix constructor; stage-1 type-shape check (R10201)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-23T15:45:37Z"
updated = "2026-12-25T06:48:22Z"
scope = ["docs/spec/**", "crates/regolith/regolith-syntax/**", "conformance/lithos/**", "tools/grammar/**", "changelog.d/**"]

[[acceptance]]
text = "grammar.ebnf.md type_prim and opt_prim derive []?T, [4]?T, &?T, &mut ?T, []?T!E, ?[]?T, [][]?T, []?&T and refuse ??T, []??T, &??T, a ? with no operand; DECISIONS row added; regolith-syntax refuses those and []%% in let/fn type positions as R10201 syntax_unexpected; corpus cases and grammar gate agree"
bound = true
+++
