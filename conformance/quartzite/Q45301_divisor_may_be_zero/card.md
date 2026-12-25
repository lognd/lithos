### Q45301 divisor_may_be_zero

Status: current

Rule: a division whose divisor interval contains zero (B3.8) (quartzite 3.1, 3.2). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn ratio(total: int<0..=1000>, hits: int<0..=100>) -> int<0..=1000> {
    return total /_ hits;
}
```
Expected: `Q45301 divisor_may_be_zero` at `src/main.qz:2:21`.

Fix (`accept/`): narrow the divisor's interval to exclude zero (`hits: int<1..=100>`).

Test:
```toml
schema = 1
code = "Q45301"
slug = "divisor_may_be_zero"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:21"
message_contains = ["hits", "zero"]
witness = {}
[accept]
allow = []
```
