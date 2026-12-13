### Q34123 error_dropped_on_return
Status: current

**Pending, not decided** (needs Logan: [open_questions.md](../../../../docs/notes/open_questions.md) B6 (narrow the row to `orelse {}`; XH6SC52 gap2 D4, V2PMYQM S2-4)). Kept under `_pending/`, which the lint and the runner skip; move it to `conformance/quartzite/` (merging with any stub of the same name) once the question is ruled.

Rule: bare `orelse return` or `orelse {}` drops the error uncounted (23.1). Layer: quartzite stage 3.

Refusing source (`refuse/src/main.qz`):
```quartzite
shared q: queue<u8, 4> = .empty;
task feed(qq: shared queue<u8, 4>) {
    lock qq budget 5us { qq.push(1) orelse {}; }
}
run feed(q) every 10ms deadline 10ms budget 5us;
```
Expected: `Q34123 error_dropped_on_return` at `src/main.qz:3:37`.

Fix (`accept/`): end the release (`orelse return`) or count the drop.

Why this source: Written to the recommendation of open question B6 (narrow the row to the silent fall-through `orelse {}`, so that s01 `monitor` and the CARDS `Q26502` accept source, which write `orelse return`, stay accepted). Under the row as printed today the accept source is refused too, so the case cannot be decided until Logan rules.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
