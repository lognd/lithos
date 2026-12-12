### Q44302 release_eps_breach
Rule: the release image differs from the host build by more than the `rel_eps` terms allow (35.4, 39.1a). Layer: quartzite stage 4 (release relation against the run results).

Refusing source (`refuse/src/main.qz`):
```quartzite
unmodelled rel_eps { a6: param on i_dq = band(+-0.001A) source("authored") retire: twin }
variant release within(rel_eps);       // fixture TestResult@2: twin vs sim differ by 0.004 A
```
Fix (`accept/`): the band of the error analysis: `band(+-0.005A) source("rounding analysis, f32 ulp x op count")`.

Test:
```toml
schema = 1
code = "Q44302"
slug = "release_eps_breach"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["rel_eps", "a6"]
witness = {}
[accept]
allow = []
```
