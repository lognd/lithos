Q07011 fact_bool_spelling
a boolean fact of a chip or part file written `yes` or `no`
fix: write `true` or `false`

Status: current. Stub: written before the check is built; the sources below are the case to turn into refuse/ and accept/ when the runner takes a profile slot with a located fact refusal. The reader tests are `crates/quartzite/quartzite-front/tests/facts.rs` (`yes_and_no_on_a_boolean_fact_are_refused_with_the_spelling_code`).

A boolean fact is `true` or `false` (lithos 3.2). The facts are `exec`, `xip`, `speculative_fill`, `can_disable`, `stoppable`, `reconfigurable_while_running`, `anfoff` and `save_in_isr`. Layer: quartzite stage 0 (fact DB), at the fact's file and line.

Refuse: `addrspace data { word: 8bit, pointer: u32, access: rw, exec: no, latency: 2 }`.
Accept: `addrspace data { word: 8bit, pointer: u32, access: rw, exec: false, latency: 2 }`.
