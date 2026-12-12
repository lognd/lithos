### Q25002 store_loop_carried_not_affine
Status: current

Rule: loop-carried store whose step is not affine (quartzite 3.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn total(x: [1000]int<0..=4095>, y: [1000]int<0..=4095>) -> int<0..=4_095_000> {
    var acc: int<0..=4_095_000> = 0;
    for i in 0..1000 { acc = acc + x[i]; acc = acc + y[i]; }
    acc
}
```
Expected: `Q25002 store_loop_carried_not_affine` at `src/main.qz:3:24`.

Fix (`accept/`): declare the bound the loop reaches, `int<0..=8_190_000>` (B3.8).
