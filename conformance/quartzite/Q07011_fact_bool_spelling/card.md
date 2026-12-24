### Q07011 fact_bool_spelling
Status: current

Rule: a boolean fact of a chip or part file is `true` or `false`, never `yes` or `no` (lithos 3.2; R2-11). The facts are `exec`, `xip`, `speculative_fill`, `can_disable`, `stoppable`, `reconfigurable_while_running`, `anfoff` and `save_in_isr`. Layer: quartzite stage 0 (fact DB), at the fact's file and line.

Each side is a minimal workspace, laid out as a user's tree: a root `lithos.toml`, a one-line member source `src/main.qz`, and `pkgs/` holding the two fact packages stage 0 needs before it reaches any boolean (`lib.arm`: the architecture and its `scb` and `nvic` block files, copied from `examples/blinky`; `lib.st`: the part file). The runner copies a side whole to scratch and runs the verb in it, so no runner slot is needed; `crates/quartzite/qz/tests/fact_case.rs` runs the case with `qz` standing in for `lithos`.

Refusing source (`refuse/pkgs/lib.st/stm32g474.qzf`):
```
part: lib.st.stm32g474ceu6;
addrspace data { word: 8bit, pointer: u32, access: rw, exec: no, latency: 2 }
```
Expected: `Q07011 fact_bool_spelling` at `pkgs/lib.st/stm32g474.qzf:2:56`, the position the reader prints (the `exec` key of the row; the `no` itself is at column 62, which the reader does not report). The message is ``A boolean fact of a chip or part file written `yes` or `no`; write `true` or `false`.``; the case checks three fragments.

Fix (`accept/`): `exec: false`. The accept side clears stage 0; `qz check` then stops with exit 3 (`a program of 0 carries` is not built), because the case carries no board netlist. The runner judges the accept side on diagnostics only, so this does not fail the case.
