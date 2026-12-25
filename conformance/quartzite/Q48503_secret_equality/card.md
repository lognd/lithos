### Q48503 secret_equality

Status: current

Rule: `==` on a `secret` value (B26.2) (quartzite 26). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn accept() { }
fn verify(mac: [16]u8, expected: secret [16]u8) {
    if mac == expected { accept(); }
}
```
Expected: `Q48503 secret_equality` at `src/main.qz:3:8`.

Fix (`accept/`): compare with `ct_eq(mac, expected)`.

Test:
```toml
schema = 1
code = "Q48503"
slug = "secret_equality"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:3:8"
message_contains = ["==", "secret", "ct_eq"]
witness = {}
[accept]
allow = []
```
