### Q18214 step_cycle
Status: current

Rule: cycle in step `needs` (quartzite 28.4). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
test bringup for board {
    step a observe "first" needs [b] { }
    step b observe "second" needs [a] { }
}
```
Expected: `Q18214 step_cycle` at `src/main.qz:2:28`.

Fix (`accept/`): break the cycle (drop `needs [b]` on `a`).
