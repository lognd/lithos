### Q34242 continue_outside_loop
Status: current

Rule: a `continue` after `orelse` or `catch` outside any loop in a task body (21.3). The message advises `return` after the word that stands there. Variant: `orelse`. Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared level: u8 = 0;
task follow(cmd: Latest<u8>) {
    let d = cmd.get() orelse continue;
    _ = d;
}
run follow(level) every 1ms deadline 1ms budget 10us;
```
Expected: `Q34242 continue_outside_loop` at `src/main.qz:3:30`.

Fix (`accept/`): `orelse return` to give up this release (machine-applicable fix-it, 21.3; B21.19).

Source authored for this case from its decision row; both sources parse, no check has run.
