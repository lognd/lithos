+++
id = "01MAP55N6GTZRBRNNKEPTYB9P7"
title = "Random bytes never crash a reader of files that come from outside"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:39Z"
updated = "2026-12-25T08:30:39Z"
idempotency_key = "plan-1-0-D-265"
aliases = ["plan D-265"]
labels = ["1.0", "area-d", "creates:fuzz/**"]
scope = [".github/workflows/nightly.yml", "fuzz/**"]

[[links]]
kind = "blocked-by"
target = "01MAP53AJWP5C7KQG5P5KZT6KJ"

[[acceptance]]
text = "Programs, boards, part files, lithos.toml, netlists, KiCad files and the answers of a boot loader each have a fuzz target that runs ten minutes a night from the files of the corpus. A crash, a run over 1 s or over 1 GB opens an issue with its input, and the input becomes a test."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: lithos 14.6.5 gate 9.

Red test: fuzz/fuzz_targets/program.rs.

cargo-fuzz asks for a nightly compiler: a workspace of its own outside the root one, as the owner's project frob does it. Readers of TOML and of the netlist first.
