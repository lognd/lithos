### Q10311 spelling_arrow_kind_word
Status: current

Rule: leading route/stream/vector word on an arrow (quartzite 2.6, 22.2). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
let t1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
task on_tick() { }
route t1.update -> run on_tick() budget 2us;
```
Expected: `Q10311 spelling_arrow_kind_word` at `src/main.qz:3:1`.

Fix (`accept/`): delete the kind word.
