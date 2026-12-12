### Q18215 observe_text_missing
Status: current

Rule: `observe` with no text (quartzite 28.4). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
test bringup for board {
    step blink observe "" { }
}
```
Expected: `Q18215 observe_text_missing` at `src/main.qz:2:24`.

Fix (`accept/`): write the human check text.
