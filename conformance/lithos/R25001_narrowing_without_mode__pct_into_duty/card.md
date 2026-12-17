### R25001 narrowing_without_mode
Status: current

Rule: a `pct<u16>` (0%..=655.35%) is not stored in `Duty` (0%..=100%) without a mode; the reverse is exact (quartzite 8.1, N14-L498). Layer: kernel type spine, stage 2.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: pct<u16>) -> Duty { x }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:29`.

Fix (`accept/`): store the narrower `Duty` into the wider `pct<u16>`, or convert with `.to(Duty, .round, .sat)`.
