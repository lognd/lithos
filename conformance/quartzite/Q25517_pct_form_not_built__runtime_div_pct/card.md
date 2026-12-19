### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: pct divided by a run-time pct is refused; the message says not built in v0 and names no .to remedy (N14-L790 H1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>, b: pct<u16>) -> pct<u16> { a / b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:46`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
