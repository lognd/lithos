### Q34005 effect_fpu_in_interrupt_unsaved
Status: current

Rule: fpu effect in an interrupt without save_in_isr (15.1, 20.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
shared level: f32 = 0.0;
fn on_edge(m: shared f32) inside interrupt { m.write(m.read() * 1.5); }
rx_edge -> on_edge(level) budget 2us;
```
Fix (`accept/`): keep float arithmetic out of the handler: count in `u16` (the prelude runtime is G.1, `fpu: save_in_isr(false)`; s09 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34005"
slug = "effect_fpu_in_interrupt_unsaved"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:56"
message_contains = ["fpu", "on_edge"]
witness = {}
[accept]
allow = []
```

Corrected by ticket ~C2NSS8F: every `lock` body carries `budget 5us`. Under the CARDS prelude runtime (`timing: measured`, a non-static posture) a lock body without a declared bound is `Q34601 timing_lock_body_unbounded` (21.1 "Lock bodies are bounded everywhere"), which the runs did not allow.
