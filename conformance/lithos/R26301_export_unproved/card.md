R26301 export_unproved
an export whose `proved_by` no passing `proof` carry closes, or whose only proof is `unproved: <what>` (4.6; 2.4.6 check 12); not waivable (decision Q174
fix: write `require <name>: .. proves <export>` in `<prover>`, or, until the prover exists, site `assume(no_prover, ..)` on the export and write `at assumed` on it
