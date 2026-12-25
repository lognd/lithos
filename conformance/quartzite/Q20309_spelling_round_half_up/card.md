### Q20309 spelling_round_half_up
Status: current

Rule: .round_half_up (quartzite 2.6, 8.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn narrow(x: fixed<i32, frac: 20>) -> q15 { x.to(q15, .round_half_up, .sat) }
```
Expected: `Q20309 spelling_round_half_up` at `src/main.qz:1:56`.

Fix (`accept/`): write `.round` (a suggestion: it differs on negative ties, 8.1).
