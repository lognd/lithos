### Q34123 error_dropped_on_return
Status: current

Rule: a handler that takes an error and does nothing, in a periodic or interrupt context, drops the error and keeps running (23.1, decisions N14-Q176 and N14-M267). Variant: the arm `_ => {}`, which takes the errors with the none. Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
error StoreError = Missing | Corrupt;
fn load(k: u8) -> ?u8!StoreError;
fn show(v: u8);
task page(k: shared u8) {
    match load(k.read()) { ok(v) => show(v), _ => {} }
}
shared key: u8 = 0;
run page(key) every 10ms deadline 10ms budget 20us;
```
Expected: `Q34123 error_dropped_on_return` at `src/main.qz:5:46` (the arm).

Fix (`accept/`): give the none an arm of its own and let `_` return.

Source authored for this case from its decision row; both sources parse, no check has run.
