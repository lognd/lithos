### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `catch` on an absence, a full queue (21.1: `push(x) -> ?void`). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared q: queue<u8, 4> = .empty;
task feed(qq: shared queue<u8, 4>) {
    lock qq budget 5us { qq.push(1) catch return; }
}
run feed(q) every 10ms deadline 10ms budget 5us;
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:3:37` (the word); the message says that `qq.push(1)` can be absent, that the word for that is `orelse`, and that `catch` is for a failure.

Fix (`accept/`): write `orelse`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
