# G40302 `comb_path_unassigned`, cause: an `out` port assigned under an `if` with no `else`

Status: current

Second case of `G40302 comb_path_unassigned` (lithos 11.11 directory rule 3, qualifier `if_without_else`), ticket F8NM0X9: the code's first case does not exercise this cause. The refusing and accepting sources are `refuse/src/main.gln` and `accept/src/main.gln`; the rule is 6.3 (`p = expr;`): an `out` port is assigned on every path, and the path `go` false assigns nothing. The primary span is the port declaration because the template names no read site (finding F-G07 in docs/spec_review). Nothing was run: no galena compiler exists yet.
