### R25009 fixed_precision_lost
Status: current

Rule: a digit past the step (0.01%) of a `pct<u16>` shared initial value is refused, never rounded (N14-L585). Layer: quartzite stage 2, the front end. The sides are `examples/blinky/blinky/blinky.qz` with one `shared` item on line 24; run by `crates/quartzite/quartzite-front/tests/shared_pct_cases.rs`.

Refusing source (`refuse/src/main.qz`, line 24):
```quartzite
shared p: pct<u16> = 37.505%;
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:24:22`.

Fix (`accept/`): `shared p: pct<u16> = 37.50%;`. The first read returns the mantissa 3750.
