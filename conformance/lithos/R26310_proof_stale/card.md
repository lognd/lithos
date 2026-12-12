R26310 proof_stale
a `proof` carry whose stored `request_hash` differs from the hash recomputed from (a) the `expr_hash` or `term_hash` of what it proves as now stated and (b) the prover's current inputs (CANON K32), at the ledger join; every proof the join sees was returned by this run, so it marks a prover that read an input it did not record (a tool defect, case kind `defect`, lithos 11.11; decision N14-L46)
fix: a defect of `<prover>`: it read an input it did not record; report it against the toolchain with the case (exit class 3)
