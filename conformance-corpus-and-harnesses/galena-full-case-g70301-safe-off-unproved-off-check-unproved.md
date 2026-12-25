+++
id = "01MA62HZD3M9FCA0B75JPM773G"
title = "galena: full case G70301_safe_off_unproved__off_check_unproved (bound_k fixture); SatFace reversal already landed"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-19T02:37:06Z"
updated = "2026-12-25T06:46:45Z"
scope = ["conformance/galena/G70301_safe_off_unproved__off_check_unproved/**", "conformance/galena/DEFECTS.md"]

[[acceptance]]
text = "The stub case becomes a full case: refuse/ and accept/ workspaces differ only in the proofs record for galena:bridge.br.off_check (unproved:bound_k vs proved), per N14-L644/N14-L652"
bound = true

[[acceptance]]
text = "expect.toml carries a refuse stanza at src/main.gln:8:5 with witness cause off_check_unproved and reason bound_k; conformance_lint and gates pass"
bound = true

[[acceptance]]
text = "DEFECTS.md no longer calls the case a stub; SatFace vector E1-E13 S1-S5 H1-H6 verified already present in quartzite-mid tests (ticket ~DDJCTDZ), no code change"
bound = true
+++

Class expedite: ~QNV3Y2V overdue (galena follow-ups). Other reasons (vacuous, timeout, bmc_unavailable) are not source-reachable; timeout may be a sibling case once a ruling names the directory qualifier.
