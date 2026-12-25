### Q20307 spelling_sensor_shared_mux
Status: current

Rule: `mux N: shared T from S every d` instead of std.publish (quartzite 2.6, 12.5). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`, prelude `pwm`):
```quartzite
mux ia_latest: shared A<fixed<i16, frac: 11>> +/- auto from ia every 1ms;
```
Expected: `Q20307 spelling_sensor_shared_mux` at `src/main.qz:1:1`.

Fix (`accept/`): write the `shared` and the `std.publish` run line (12.5).

Note: The element type of `ia` is taken from the G.1 sensor; the budget is the author's.
