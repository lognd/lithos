### Q20303 spelling_static_immutable
Status: current

Rule: immutable static (quartzite 2.6, 19.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
static limit: u16 = 100;
```
Expected: `Q20303 spelling_static_immutable` at `src/main.qz:1:1`.

Fix (`accept/`): write `const` (the suggestion of 19.1).
