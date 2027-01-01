+++
id = "01M9PM4PZ3RE2R7E3MR5HZKW1M"
title = "Code quality: 26 grimble code findings in crates (COH001/COH003/DUP001/ERR002/LARGE001/LOG001)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-13T02:36:35Z"
updated = "2027-01-01T05:06:55Z"
scope = ["crates/**", "grimble.toml"]

[[acceptance]]
text = "Given the four COH001 findings in regolith-uncertain tests/band.rs, when the tests run, then each test does one job and the same cases still pass"
bound = true
+++

grimble check (0.533.4) code findings classified as code defects by ~QG50J2N. Fix or justify each; do not waive to lower the count. `LOG001` on crates/lithos/lithos-conformance/src/log.rs: it is that crate's logging layer but is not in grimble.toml `[log] modules`; add it there (config) rather than rewrite.

- `LOG001` crates/lithos/lithos-conformance/src/log.rs:14 direct output (stdout via `std.io.stdout`): obtains the global stdout handle; every Write method on it is an o
- `LOG001` crates/lithos/lithos-conformance/src/log.rs:32 direct output (stdout via `std.io.stdout`): obtains the global stdout handle; every Write method on it is an o
- `LOG001` crates/lithos/lithos-conformance/src/log.rs:40 direct output (stderr via `std.io.stderr`): obtains the global stderr handle. Route it through the logging lay
- `LARGE001` crates/regolith/regolith-carry/src/carry.rs:482 `parse` is 436 lines long, over the limit of 400
- `COH003` crates/regolith/regolith-carry/src/hashes.rs:93 `hash` mixes abstraction levels (2 layers apart, more than 1): canonical_body (layer 3) next to k8_hash (layer
- `COH003` crates/regolith/regolith-carry/src/hashes.rs:114 `self_hash` mixes abstraction levels (2 layers apart, more than 1): self_hash_preimage (layer 3) next to sha25
- `COH001` crates/regolith/regolith-carry/tests/accept.rs:155 `inline_body_over_64_kib_is_refused` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-carry/tests/accept.rs:235 `r00809_origin_fields_missing` does 3 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-carry/tests/accept.rs:287 `r00813_platform_scope_mismatch` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-carry/tests/integrity.rs:74 `malformed_bytes_are_malformed` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-num/tests/canonical.rs:88 `cn_round_trips_both_ways` does 2 independent jobs; extract each job into its own unit
- `COH003` crates/regolith/regolith-profile/src/iv.rs:45 `floor_p` mixes abstraction levels (4 layers apart, more than 1): ulp (layer 4), sub (layer 4), point (layer 4
- `COH003` crates/regolith/regolith-profile/src/iv.rs:55 `ceil_p` mixes abstraction levels (4 layers apart, more than 1): ulp (layer 4), add (layer 4), point (layer 4)
- `COH001` crates/regolith/regolith-profile/src/iv.rs:170 `floor_and_ceil_at_p_bits` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-profile/tests/expm.rs:56 `squaring_count_follows_theta_13` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-profile/tests/routines.rs:72 `bisection_step_count_is_the_bound` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-profile/tests/routines.rs:180 `interpolate_refusals` does 2 independent jobs; extract each job into its own unit
- `ERR002` crates/regolith/regolith-store/tests/store.rs:13 the result of a fallible call is discarded; handle the error or say why it is safe to drop
- `COH001` crates/regolith/regolith-sym/tests/sym.rs:566 `sym_fuel_and_error_accessors` does 3 independent jobs; extract each job into its own unit
- `DUP001` crates/regolith/regolith-syntax/src/check.rs:248 3 copies of a 63-token block, identical: crates/regolith/regolith-syntax/src/check.rs:248, crates/regolith/reg
- `COH003` crates/regolith/regolith-uncertain/src/expr.rs:132 `witness` mixes abstraction levels (2 layers apart, more than 1): flip (layer 4) next to radd (layer 2); extra
- `COH001` crates/regolith/regolith-uncertain/tests/band.rs:122 `elementary_point_cases` does 4 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-uncertain/tests/band.rs:169 `abs_kink_inside_range_is_hull_and_recorded` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-uncertain/tests/band.rs:269 `stat_refusals` does 2 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-uncertain/tests/band.rs:425 `source_identity_and_fresh_forms` does 5 independent jobs; extract each job into its own unit
- `COH001` crates/regolith/regolith-uncertain/tests/units.rs:126 `transcendental_operands_must_be_dimensionless` does 2 independent jobs; extract each job into its own unit
