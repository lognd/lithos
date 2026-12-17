### R25009 fixed_precision_lost
Status: current

Rule: a constant off the 0.01 percent step is refused (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f() -> pct<u16> { 69.005% }
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:1:22`.

Fix (`accept/`): write `.to(pct<u16>, .round)` or a constant on the step.
