### Q20313 state_bracket_repeated
Status: current

Rule: a handle type takes one state bracket; a second bracket after it (`Valve[Closed][Open]`) is refused at the second `[`. The message names the repeated bracket and offers no rewrite. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(a: Valve[Closed][Open]) { }
```
Expected: `Q20313 state_bracket_repeated` at `src/main.qz:1:25`.

Accept (`accept/`): `fn pick(a: Valve[Closed]) { }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
