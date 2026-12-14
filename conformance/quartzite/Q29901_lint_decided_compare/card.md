### Q29901 lint_decided_compare
Status: current

Rule: decided comparison; an error, waived per item by `#[allow(lint_decided_compare, because: "..", expires: "2099-12-31")]` (4.2, 27.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn below(raw: u16) -> bool {
    let t: u12 = raw[15:4];
    return t < 0;
}
```
Fix (`accept/`): compare against a value the interval of `t` (0..=4095) does not decide: `t < 100` (B4 card: `t < 0` is always false).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q29901"
slug = "lint_decided_compare"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:12"
message_contains = ["t < 0"]
witness = {}
[accept]
allow = []
```
