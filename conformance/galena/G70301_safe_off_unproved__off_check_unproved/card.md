# G70301 `safe_off_unproved`, outcome `off_check_unproved` (reason `bound_k`)

Status: current

Case of `G70301 safe_off_unproved` (qualified `__off_check_unproved`, lithos 11.11 directory rule 3; the unqualified case is the outcome `off_check_refuted`), decisions GA-62, GA-66, N14-L611 and N14-L644: the off-proof of the `std.half_bridge` `br` is neither `proved` nor refuted, so the safe-off claim is unproved; an error in `check` and in `--release`, not waivable. The sources are the accepting sources of `G70301_safe_off_unproved`, unchanged; the case differs only in `carries/carries.toml`, whose record `galena:bridge.br.off_check` fixes the off-proof outcome to `unproved:bound_k` (refuse) or `proved` (accept) through the fixture proving stage of 11.11. Primary span `src/main.gln:8:5`; witness `cause = "off_check_unproved"`, `reason = "bound_k"`; fix: write the depth with `within (<n>cycles at <d>)` (6.13).

The other reasons (`vacuous`, `timeout`, `bmc_unavailable`, `uninitialized_read`) are not reachable from a source for this property; each would be a sibling directory once a rule names its qualifier. Nothing was run: no galena compiler or off-proof checker exists yet, so the case is `uncased` until one does.
