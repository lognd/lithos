### Q25203 instant_clock_mismatch
Status: current

Rule: Instants or ticks of different clocks combined (quartzite 7, 13, 14.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn later(a: Instant<tick>, b: Instant<tim1>) -> bool { b after a }
```
Expected: `Q25203 instant_clock_mismatch` at `src/main.qz:1:56`.

Fix (`accept/`): compare Instants of one clock.
