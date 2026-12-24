### Q07011 fact_bool_spelling
Status: current

**Pending, runner gap** (no owner question). Kept under `_pending/`, which the lint and the runner skip; the stub of the same name stays in `conformance/quartzite/` until the runner can run this case, then this case moves up and replaces it. The check is built: the one strict boolean reader of the facts crate refuses `yes` and `no` with `Q07011` at the value's file, line and column (tests `yes_and_no_on_a_boolean_fact_are_refused_with_the_spelling_code` in `crates/quartzite/quartzite-front/tests/facts.rs`, and the reset-case row in `tests/diag.rs`). The gap is the workspace the case needs. A fact file is read from a path dependency package of a workspace (`crates/quartzite/qz/src/workspace.rs`: the root `lithos.toml`, each `[dependencies]` package manifest and, for a `quartzite` package, every file under it), so a case that refuses a fact file must carry a root manifest, a `lib.st` package manifest and the fact set the check reads before it reaches the boolean. No quartzite case under `conformance/quartzite/` carries a `pkgs/` tree (every full case there is a `src/` of one or two files), and lithos 11.11 states no fact slot for the runner. Not established here: how the runner runs a `src/`-only case. The two fact files below are the case's core; completing it needs a decision on the minimal workspace (or a runner slot), which no ticket has taken yet.

Rule: a boolean fact of a chip or part file is `true` or `false`, never `yes` or `no` (lithos 3.2; R2-11). The facts are `exec`, `xip`, `speculative_fill`, `can_disable`, `stoppable`, `reconfigurable_while_running`, `anfoff` and `save_in_isr`. Layer: quartzite stage 0 (fact DB), at the fact's file and line.

Refusing source (`refuse/pkgs/lib.st/stm32g474.qzf`):
```
part: lib.st.stm32g474ceu6;
addrspace data { word: 8bit, pointer: u32, access: rw, exec: no, latency: 2 }
```
Expected: `Q07011 fact_bool_spelling` at `pkgs/lib.st/stm32g474.qzf:2:62` (the `no`), message ``exec: `no` is not a boolean fact; write `false` `` (the reader's text; the case checks the three fragments).

Fix (`accept/`): `exec: false`.

Why this source: the `addrspace data` row is the card of the stub, unchanged. The position is the byte of the value as the reader passes it to the span; the case tests assert the column against the file text, and the reader's own tests assert the file name. The two-line file is the smallest that carries a `part` identity; whether the full reader takes it without further rows is not run here.
