### Q10313 spelling_absent_converges_word
Status: current

Rule: absent word: converges none or converges never (quartzite 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn first_guess(x: f32) -> f32 { x }
fn next_guess(y: f32, x: f32) -> f32 { y }
anytime fn root(x: f32 in 0..=1e6) -> f32
    converges never
    residual |y| abs(y * y - x)
{
    var y = first_guess(x);
    loop { yield y; y = next_guess(y, x); }
}
```
Expected: `Q10313 spelling_absent_converges_word` at `src/main.qz:4:5`.

Fix (`accept/`): delete the `converges never` clause.
