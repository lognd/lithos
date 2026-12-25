### Q34123 error_dropped_on_return
Status: current

Rule: a handler that takes an error and does nothing, in a periodic or interrupt context, drops the error and keeps running (23.1, decisions N14-Q176 and N14-M267). Variant: `catch {}` over a `T!E`. Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LinkError = Nack;
fn send(v: u8) -> void!LinkError;
task feed() {
    send(1) catch {};
    send(2) catch return;
}
run feed() every 10ms deadline 10ms budget 20us;
```
Expected: `Q34123 error_dropped_on_return` at `src/main.qz:4:13` (the word).

Fix (`accept/`): end the release with `catch return`, which is accepted, or count the drop.

Source authored for this case from its decision row; both sources parse, no check has run.
