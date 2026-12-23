### Q20321 mode_type_state_bracket
Status: current

Rule: a mode type keeps its angle brackets: `Usart<Tx|Rx|Both>` is unchanged, and `Usart[Tx]` (a mode written as a state bracket) is refused. The message says a mode type is not a state type and offers no rewrite. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(u: Usart[Tx]) { }
```
Expected: `Q20321 mode_type_state_bracket` at `src/main.qz:1:12`.

Accept (`accept/`): `fn pick(u: Usart<Tx>) { }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
