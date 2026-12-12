### Q18213 step_needs_missing
Status: current

Rule: step `needs` a step that does not exist (quartzite 28.4). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
test bringup for board {
    step blink observe "LED blinks at 1 Hz" needs [panic_path] { }
}
```
Expected: `Q18213 step_needs_missing` at `src/main.qz:2:52`.

Fix (`accept/`): declare the step that `needs` names.
