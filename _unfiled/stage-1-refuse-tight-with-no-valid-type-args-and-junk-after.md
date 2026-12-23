+++
id = "01MAHNJM9HHT3AAFP0FE2K7GSH"
title = "stage 1: refuse tight < with no valid type args and junk after type args (X3, check 12)"
type = "bug"
category = "in-progress"
priority = "medium"
class = "expedite"
reporter = "logandapp"
created = "2026-12-23T14:41:09Z"
updated = "2026-12-23T14:41:12Z"
scope = ["regolith-syntax expr.rs parser.rs, grammar.ebnf.md check 12, DECISIONS.md N14-M238, conformance R10201 cases"]

[[acceptance]]
text = "i<n, a<b, a<b>c, f(a<b, c>d), x = a b; are R10201 syntax_unexpected; i < n, a<b>, Vec<u8>, i <n (R10207) unchanged; all existing parse tests and corpus pass"
bound = false
+++
