### Q34102 hold_on_isr_shared
Status: current

Rule: hold on an ISR-touched object (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
shared m: u8 = 0;
fn on_edge(x: shared u8) inside interrupt { lock x budget 5us { x = 1; } }
rx_edge -> on_edge(m) budget 2us;
task user(x: shared u8) { hold x within 1ms { x = 2; } }
run user(m) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): use the ceiling lock, not a hold: `lock x budget 5us { x = 2; }` (the message fix of 21.1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34102"
slug = "hold_on_isr_shared"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:5:27"
message_contains = ["m", "on_edge"]
witness = {}
[accept]
allow = []
```

Corrected by ticket ~C2NSS8F: every `lock` body carries `budget 5us`. Under the CARDS prelude runtime (`timing: measured`, a non-static posture) a lock body without a declared bound is `Q34601 timing_lock_body_unbounded` (21.1 "Lock bodies are bounded everywhere"), which the runs did not allow.
