### Q34123 error_dropped_on_return
Status: current

Rule: a handler that takes an error and does nothing, in a periodic or interrupt context, drops the error and keeps running (23.1, decisions N14-Q176 and N14-M267). Variant: `catch {}` in a handler. Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LinkError = Nack;
fn send(v: u8) -> void!LinkError;
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
fn on_edge() inside interrupt { send(1) catch {}; }
rx_edge -> on_edge() budget 2us;
```
Expected: `Q34123 error_dropped_on_return` at `src/main.qz:4:41` (the word).

Fix (`accept/`): write `catch return`.

Source authored for this case from its decision row; both sources parse, no check has run.
