### Q88004 ecc_unsupported
Rule: an `ecc` store qualifier on a profile that declares no ECC RAM (25.2). Layer: quartzite stage 8 (link: placement).

Refusing source (`refuse/src/main.qz`):
```quartzite
task log() { static hist: [64]A ecc = .zero; }
```
Fix (`accept/`): drop `ecc`, or use `mirrored(complement)`.

Test:
```toml
schema = 1
code = "Q88004"
slug = "ecc_unsupported"
emitter = "quartzite"
stage = 8
[[refuse]]
at = "src/main.qz:1:32"
message_contains = ["hist", "ECC"]
witness = {}
[accept]
allow = []
```
