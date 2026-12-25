### Q25815 outcome_op_on_non_outcome
Status: current

Rule: a handler on something that has no outcome (15.5, decision N14-M266). An `after d { .. }` block waits and then runs its block: the wait cannot fail (13.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink(led: Pin[Output]) {
    after 5ms { led.set(true); } catch { led.set(false); }
}
run blink(board.led) every 100ms deadline 100ms budget 20us;
```
Expected: `Q25815 outcome_op_on_non_outcome` at `src/main.qz:2:5`; the message says that `after 5ms { .. }` is not an outcome and that `catch` has nothing to handle.

Fix (`accept/`): delete the handler (15.5).

Source authored for this case from its decision row; both sources parse, no check has run.
