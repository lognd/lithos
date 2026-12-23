### Q20311 state_in_angle_brackets
Status: current

Rule: the state of a handle stands in square brackets after the type, never in angle brackets (`Flash<Locked>`, `Spi<Clocked>`, `Adc<Calibrated>`). The head names a handle type with states; the message names the bracket form it found and offers no rewrite. `Valve<Closed -> Open>` is already `R10201` at stage 1. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(a: Flash<Locked>) { }
```
Expected: `Q20311 state_in_angle_brackets` at `src/main.qz:1:12`.

Accept (`accept/`): `fn pick(a: Flash[Locked]) { }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
