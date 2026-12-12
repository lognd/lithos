### Q10309 spelling_poll_timeout
Status: current

Rule: poll_until(.., timeout:) (quartzite 2.6, 21.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn wait_ready(flag: shared bool) -> void!Timeout { poll_until(flag.read(), every: 1us, timeout: 100us) }
```
Expected: `Q10309 spelling_poll_timeout` at `src/main.qz:1:88`.

Fix (`accept/`): bound the wait with `within 100us`.
