### Q25604 hyst_edges_crossed
Status: current

Rule: hyst band empty (quartzite 10.2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
task watch(temp: Latest<degC<i16>>) {
    static hot: bool hyst(on: lo > 75degC, off: hi < 80degC) = false;
    let t = temp.get() orelse return;
    hot.feed(t);
}
run watch(t_motor) every 100ms budget 10us;
```
Expected: `Q25604 hyst_edges_crossed` at `src/main.qz:2:21`.

Fix (`accept/`): swap the two bounds, `hyst(on: lo > 75degC, off: hi < 80degC)`.
