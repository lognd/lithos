### Q20001 tier_type_feature_not_in_tier
Status: current

Rule: type or unit feature outside tier (`Wall` or `WallDelta` in a v0 program, 13.1; width, softfloat, units stub) (quartzite 0.5). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn log_at(t: Wall) { }
```
Expected: `Q20001 tier_type_feature_not_in_tier` at `src/main.qz:1:14`.

Fix (`accept/`): use a tick-clock `Instant` (13.1); `Wall` is a later-tier type.

Why this source: 13.1 (decision N14-Q168): in a v0 program `Wall` or `WallDelta` written as a type is `Q20001 tier_type_feature_not_in_tier`. `Instant<tick>` is the CARDS prelude's own type (`layout Stamped<T>`).

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
