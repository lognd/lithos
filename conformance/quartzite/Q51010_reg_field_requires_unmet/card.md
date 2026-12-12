### Q51010 reg_field_requires_unmet

Status: current

Rule: a write of a field whose `requires` predicate does not hold at the write (B17.4: USART1 `M` only when `UE = 0`) (quartzite 17.1, 17.3). Layer: quartzite stage 5 (register and protocol access).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn nine_bit() {
    usart1.config.modify(word_len: .bits9);
}
```
Expected: `Q51010 reg_field_requires_unmet` at `src/main.qz:2:5`.

Fix (`accept/`): clear `enable` in the same write, then set it again.

The target is an STM32 USART (`usart1.config`, its `requires enable == false` on `word_len` are part-profile facts; DEFECTS.md item 2).

Test:
```toml
schema = 1
code = "Q51010"
slug = "reg_field_requires_unmet"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:5"
message_contains = ["word_len", "enable"]
witness = {}
[accept]
allow = []
```
