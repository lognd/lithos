### R25001 narrowing_without_mode
Status: current

Rule: a constant outside the interval of the target is refused (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f() -> pct<u16> { 655.36% }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:22`.

Fix (`accept/`): write `.to(pct<u16>, .sat)` or a constant inside 0..=655.35%.
