# Agent brief (wave agents)
Status: current

Repo: C:\Users\logan\Projects\Personal\lithos (primary checkout, branch main). Windows 11 ARM64.
Read first: the repo instructions, then docs/notes/CODE_AGENT_HANDOFF.md sections 0, 3, 7.
Spec: docs/spec/ (start docs/spec/README.md). Do not edit docs/spec/.
Open owner questions, ranked: [open_questions.md](open_questions.md).
Tests of the v0 thin slice, in red/green order: [test_plan_v0.md](test_plan_v0.md).
Slice 2 (Blinky from `.qz` source), packages and interfaces: [slice2_plan.md](slice2_plan.md).
Slice 3 (`qz check` and `qz build` on the Blinky workspace), packages and holes: [slice3_plan.md](slice3_plan.md).
Slice 2 interfaces are frozen: IC-QZ in docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md; do not edit
`quartzite-front/src/{lib,types}.rs`, `quartzite-mid/src/{lib,types}.rs` or a `pub` signature (an IC bump is its own ticket).

## Workflow (frob; frob and grimble are on PATH)
1. `frob work ~<your ticket>` from the primary checkout; then work ONLY inside the worktree it
   prints (.wt/<handle>), using absolute paths. Other agents run in parallel: never edit, commit or
   stash in the primary checkout, and never touch paths outside your ticket scope.
2. Commit in the worktree. NEVER add attribution trailers to commits.
3. Bind evidence: `frob ticket evidence add ~T --provider <file|command|...> --ref ... --accepts 1`
   (see `--help`), `frob ticket fragment ~T`, commit, `frob check --ticket ~T`, then from the
   primary checkout `frob land ~T`. If land refuses, fix the cause; never force or hand-merge.
   If your work is incomplete, do not bind false evidence: commit, leave the ticket open, say so.
4. Do not push. ASCII only, `--` not em dash. Markdown you write needs a `Status: current` line
   near the top and should be linked from somewhere.
5. Every friction point or bug in frob/grimble (with the command and exact output) goes in your
   final report; do not edit COMMS/ yourself.
6. Do not spawn subagents. Final report: under 300 words, numbers, what was not verified.

## Rust on this machine

No ARM64 MSVC linker here: set `RUSTUP_TOOLCHAIN=1.98.0-x86_64-pc-windows-gnu` for every cargo and evidence run.
Commits carry no Co-Authored-By or session trailers.
