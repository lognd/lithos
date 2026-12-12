### Q19901 lint_loop_bound_is_for
Status: current

Rule: loop bound n with a counter where for fits (quartzite 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn sum8(xs: [8]u8) -> u16 {
    var s: u16 = 0;
    var i: u8 = 0;
    loop bound 8 { s = s +| xs[i].to(u16); i +%= 1; if i == 8 { break; } }
    s
}
```
Expected: `Q19901 lint_loop_bound_is_for` at `src/main.qz:4:5`.

Fix (`accept/`): write the counted loop `for i in 0..8`.

Note: A lint at its std level `report`: the record has severity report (27.5).
