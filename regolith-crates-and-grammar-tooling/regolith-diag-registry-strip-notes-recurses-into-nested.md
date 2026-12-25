+++
id = "01MA6W2CGTZXS4ASMKQSFDR8ND"
title = "regolith-diag registry: strip_notes recurses into nested parentheses; is_task_id whole-token"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-19T10:02:58Z"
updated = "2026-12-25T06:47:36Z"
scope = ["crates/regolith/regolith-diag/**"]

[[acceptance]]
text = "A decision id inside a nested parenthesis of a CODES.md meaning cell is stripped at every depth, no () or dangling separator is left, is_task_id accepts only N<digits>-<Upper><digits>, and cargo test -p regolith-diag and quartzite-front wrap_decimal pass"
bound = true
+++
