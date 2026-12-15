# G40102 `match_not_exhaustive`, cause: an integer range left a hole

Status: current

Second case of `G40102 match_not_exhaustive` (lithos 11.11 directory rule 3, qualifier `int_range`), ticket F8NM0X9: the code's first case does not exercise this cause. The refusing and accepting sources are `refuse/src/main.gln` and `accept/src/main.gln`; the rule is 6.3 (State machines) and 6.2 (`int<a..=b>`): `match` over an `int<0..=3>` must cover every value, and value 2 is in no arm. Nothing was run: no galena compiler exists yet.
