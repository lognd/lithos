+++
id = "01MAHNJM9HHT3AAFP0FE2K7GSH"
title = "stage 1: refuse tight < with no valid type args and junk after type args (X3, check 12)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-23T14:41:09Z"
updated = "2026-12-25T06:48:20Z"
scope = ["regolith-syntax expr.rs parser.rs, grammar.ebnf.md check 12, DECISIONS.md N14-M238, conformance R10201 cases", "conformance/lithos/R10201_syntax_unexpected__tight_lt/accept/src/main.qz", "conformance/lithos/R10201_syntax_unexpected__tight_lt/card.md", "conformance/lithos/R10201_syntax_unexpected__tight_lt/expect.toml", "conformance/lithos/R10201_syntax_unexpected__tight_lt/refuse/src/main.qz", "conformance/lithos/R10201_syntax_unexpected__type_args_junk/accept/src/main.qz", "conformance/lithos/R10201_syntax_unexpected__type_args_junk/card.md", "conformance/lithos/R10201_syntax_unexpected__type_args_junk/expect.toml", "conformance/lithos/R10201_syntax_unexpected__type_args_junk/refuse/src/main.qz", "crates/regolith/regolith-syntax/src/check.rs", "crates/regolith/regolith-syntax/src/expr.rs", "crates/regolith/regolith-syntax/src/parser.rs", "crates/regolith/regolith-syntax/tests/expr.rs", "docs/spec/DECISIONS.md", "docs/spec/lithos/03_syntax/grammar.ebnf.md", "tools/grammar/check_grammar.py"]

[[acceptance]]
text = "i<n, a<b, a<b>c, f(a<b, c>d), x = a b; are R10201 syntax_unexpected; i < n, a<b>, Vec<u8>, i <n (R10207) unchanged; all existing parse tests and corpus pass"
bound = true
+++
