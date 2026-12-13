### Q34111 hold_untimed_suspension
Status: current

Rule: untimed await, await c or sleep_until inside a hold body (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
event btn_ev;
shared m: u8 = 0;
task press(e: event, mm: shared u8) {
    hold mm within 2ms { await e; }
}
run press(btn_ev, m) every 10ms deadline 10ms budget 10us;
```
Fix (`accept/`): time the wait: `await e within 1ms orelse return;` (the message fix of 21.1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34111"
slug = "hold_untimed_suspension"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:26"
message_contains = ["btn_ev"]
witness = {}
[accept]
allow = []
```
