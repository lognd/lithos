### Q20311 state_in_angle_brackets
Status: current

Rule: the state of a handle stands in square brackets after the type, never in angle brackets (`Flash<Locked>`, `Spi<Clocked>`, `Adc<Calibrated>`). The head names a handle type with states; the message names the bracket form it found and offers no rewrite. `Valve<Closed -> Open>` is already `R10201` at stage 1. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(a: Flash<Locked>) { }
```
Expected: `Q20311 state_in_angle_brackets` at `src/main.qz:1:12`, and at `2:13` (`Frame<Owned>`) and `3:13` (`Frame<Stale>`): the `Frame` states are `Owned` and `Stale` (41.9), written `Frame[Owned]` and `Frame[Stale]`.

Accept (`accept/`): `fn pick(a: Flash[Locked]) { }`, `Frame[Owned]`, `Frame[Stale]`, `&mut Frame[Owned]`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
