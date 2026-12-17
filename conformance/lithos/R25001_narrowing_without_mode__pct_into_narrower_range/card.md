### R25001 narrowing_without_mode
Status: current

Rule: a ranged pct is stored only in a ranged pct whose interval contains it (quartzite 8.1, N14-L498). Layer: kernel type spine, stage 2.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: pct<u16, 0%..=100%>) -> pct<u16, 10%..=90%> { x }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:55`.

Fix (`accept/`): use a contained interval.
