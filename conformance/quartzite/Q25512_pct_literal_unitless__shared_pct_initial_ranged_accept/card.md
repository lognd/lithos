### Q25512 pct_literal_unitless
Status: current

Rule: a ranged `pct` shared object takes a percent constant inside its interval; a bare number is refused (N14-L585). Layer: quartzite stage 2, the front end. The sides are `examples/blinky/blinky/blinky.qz` with one `shared` item on line 24; run by `crates/quartzite/quartzite-front/tests/shared_pct_cases.rs`.

Refusing source (`refuse/src/main.qz`, line 24):
```quartzite
shared p: pct<u16, 10%..=90%> = 50;
```
Expected: `Q25512 pct_literal_unitless` at `src/main.qz:24:33`.

Fix (`accept/`): `shared p: pct<u16, 10%..=90%> = 50%;`. The first read returns the mantissa 5000.
