### Q10316 spelling_match_vs
Status: current

Rule: `match x vs b` three-way compare (quartzite 2.6, 10.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn side(x: u8) -> u8 { match x vs 10..=20 { below => 0, inside => 1, above => 2 } }
```
Expected: `Q10316 spelling_match_vs` at `src/main.qz:1:32`.

Fix (`accept/`): match on `x.cmp(10..=20)` with the `Side` members.
