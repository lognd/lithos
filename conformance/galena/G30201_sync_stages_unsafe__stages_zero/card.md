# G30201 `sync_stages_unsafe`, cause: stages: 0, the lower boundary

Status: current

Second case of `G30201 sync_stages_unsafe` (lithos 11.11 directory rule 3, qualifier `stages_zero`), ticket F8NM0X9: the code's first case does not exercise this cause. The refusing and accepting sources are `refuse/src/main.gln` and `accept/src/main.gln`; the rule is 6.7 (the six crossing primitives): `stages` below 2 is refused, so 0 is refused like 1; the width kind of `stages` does not admit 0 as a different code. Nothing was run: no galena compiler exists yet.
