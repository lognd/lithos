### Q20312 state_bracket_list
Status: current

Rule: a bracket after a handle type holds one state, or several joined by `|` for "in one of these" on an owned value; states are not listed with a comma (`Valve[Closed, Open]`). The message names the comma form and says what the bracket takes; it offers no rewrite. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(a: Valve[Closed, Open]) { }
```
Expected: `Q20312 state_bracket_list` at `src/main.qz:1:12`.

Accept (`accept/`): `fn pick(a: Valve[Closed | Open]) { }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
