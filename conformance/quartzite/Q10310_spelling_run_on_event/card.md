### Q10310 spelling_run_on_event
Status: current

Rule: run t(..) on e (quartzite 2.6, 22.2). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
let t1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
task on_tick() { }
run on_tick() on t1.update budget 2us;
```
Expected: `Q10310 spelling_run_on_event` at `src/main.qz:3:1`.

Fix (`accept/`): write the arrow, `t1.update -> run on_tick() budget 2us;`.
