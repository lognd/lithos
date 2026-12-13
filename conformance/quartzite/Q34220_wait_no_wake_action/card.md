### Q34220 wait_no_wake_action
Status: current

Rule: untimed wait whose object has no wake action at all (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
event go;
task waiter(e: event) {
    await e;
}
run waiter(go) background;
```
Fix (`accept/`): add a closed-class wake action: `task kick(e: event) { e.signal(); }` run `every 10ms`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34220"
slug = "wait_no_wake_action"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["go"]
witness = {}
[accept]
allow = []
```
