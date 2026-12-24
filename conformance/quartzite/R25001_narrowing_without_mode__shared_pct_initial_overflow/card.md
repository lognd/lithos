### R25001 narrowing_without_mode
Status: current

Rule: a `pct<u16>` shared initial value whose mantissa (65536) is outside `0..=65535` is refused (N14-L585). Layer: quartzite stage 2, the front end. The sides are `examples/blinky/blinky/blinky.qz` with one `shared` item on line 24; run by `crates/quartzite/quartzite-front/tests/shared_pct_cases.rs`.

Refusing source (`refuse/src/main.qz`, line 24):
```quartzite
shared p: pct<u16> = 655.36%;
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:24:22`.

Fix (`accept/`): `shared p: pct<u16> = 655.35%;`. The first read returns the mantissa 65535.
