### Q03306 vector_unknown
Status: current

Rule: unknown source <s>; candidates: <list> (quartzite 20.2). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`, prelude `pwm`):
```quartzite
interrupt fn on_upd() { }
board.tim1.updat -> on_upd() budget 2us;
```
Expected: `Q03306 vector_unknown` at `src/main.qz:2:1`.

Fix (`accept/`): spell the vector `board.tim1.update`.
