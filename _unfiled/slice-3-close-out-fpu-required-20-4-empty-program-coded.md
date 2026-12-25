+++
id = "01M9RB0WFWTPC3NCCPMRKT54G3"
title = "Slice 3 close-out: fpu required (20.4), empty program coded, startup window and reset_system with no watchdog, cheap WP-R remainders, workspace gates green"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-13T18:35:41Z"
updated = "2026-12-25T06:38:29Z"
scope = ["crates/**", "docs/notes/**", "docs/spec/**", "changelog.d/**", "COMMS/**", "conformance/**", "Cargo.lock"]

[[acceptance]]
text = "Given the new findings tests, when cargo test -j 2 -p qz --test wp_r_findings runs, then every row passes (each was red first)"
bound = true

[[acceptance]]
text = "Given main after the change, when cargo test -j 2 --workspace and cargo clippy -j 2 --workspace --all-targets -- -D warnings run, then both pass"
bound = true
+++
