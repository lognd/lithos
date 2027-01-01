+++
id = "01MB7WXRDMFWZK08AVKW9V35W6"
title = "Code quality: remaining 22 grimble code findings in crates (COH001/COH003/DUP001/ERR002/LARGE001/LOG001)"
type = "chore"
category = "done"
outcome = "wont-fix"
priority = "low"
class = "expedite"
points = 5
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T05:52:51Z"
updated = "2027-01-01T17:28:39Z"
labels = ["quartzite"]
scope = ["crates/**", "grimble.toml"]

[[acceptance]]
text = "Given the 22 listed findings, when grimble check runs, then each is fixed or justified in code (no waiver) and the tests still pass"
bound = false
+++

The remaining 22 of the 26 grimble code findings of ~5HZKW1M (the four COH001 in regolith-uncertain tests/band.rs are done). Fix or justify each; do not waive to lower the count. Re-run `grimble check` first: lines may have moved.

- `LOG001` crates/lithos/lithos-conformance/src/log.rs:14, :32, :40 -- it is that crate's logging layer but is not in grimble.toml `[log] modules`; add it there (config) rather than rewrite.
- `LARGE001` crates/regolith/regolith-carry/src/carry.rs:482 `parse` 436 lines, limit 400.
- `COH003` regolith-carry/src/hashes.rs:93 `hash`, :114 `self_hash`.
- `COH001` regolith-carry/tests/accept.rs:155, :235, :287; tests/integrity.rs:74.
- `COH001` regolith-num/tests/canonical.rs:88.
- `COH003` regolith-profile/src/iv.rs:45 `floor_p`, :55 `ceil_p`; `COH001` iv.rs:170.
- `COH001` regolith-profile/tests/expm.rs:56; tests/routines.rs:72, :180.
- `ERR002` regolith-store/tests/store.rs:13.
- `COH001` regolith-sym/tests/sym.rs:566.
- `DUP001` regolith-syntax/src/check.rs:248 (3 copies of a 63-token block).
- `COH003` regolith-uncertain/src/expr.rs:132 `witness`; `COH001` regolith-uncertain/tests/units.rs:126.
