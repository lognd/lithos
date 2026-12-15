# G40101 `match_overlap`, cause: an enum variant named by two arms

Status: current

Second case of `G40101 match_overlap` (lithos 11.11 directory rule 3, qualifier `enum_arm_twice`), ticket F8NM0X9: the code's first case does not exercise this cause. The refusing and accepting sources are `refuse/src/main.gln` and `accept/src/main.gln`; the rule is 6.3: arms of one `match` are disjoint, so a repeated variant overlaps itself; the span is the second arm. Nothing was run: no galena compiler exists yet.
