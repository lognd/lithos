+++
id = "01MAHXZQ88AB47RQGF6HZQ80VA"
title = "R2 grammar slice: state bracket Type[S], exits on E -> U, Dev@2[Open] lexer, check 16, formatter [S]"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-23T17:08:06Z"
updated = "2026-12-25T06:48:26Z"
scope = ["crates/regolith/regolith-syntax/**", "docs/spec/lithos/03_syntax/**", "docs/spec/quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/**", "docs/spec/DECISIONS.md", "tools/grammar/**", "conformance/lithos/**", "changelog.d/**"]

[[acceptance]]
text = "Type[S], [S -> T] with on exits, Dev@2[Open] glue, refusals (Valve [..], Valve[], Valve[Closed]<r>, Valve<A -> B>, exit without arrow) are tested in regolith-syntax and conformance/lithos; formatter writes [S] only without an on exit; grammar hunks R1,R3..R8,T1,T2 and the [states] tail applied; check_grammar.py new_fail=0; DECISIONS rows R2-01,R2-02,R2-03,R2-05,R2-13 written"
bound = true
+++
