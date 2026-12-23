### Q10308 spelling_wrap_store_mode
Status: current

Rule: store mode u16 wrap (quartzite 2.6, 3.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task count() { static c: u16 wrap = 0; c +%= 1; }
run count() every 10ms budget 5us;
```
Expected: `Q10308 spelling_wrap_store_mode` at `src/main.qz:1:29`.

Fix (`accept/`): type the state `wrapping u16` (the suggestion of 3.1; `lithos fmt` does not apply it).
