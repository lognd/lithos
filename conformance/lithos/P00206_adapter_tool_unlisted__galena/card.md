### A96. `P00206 adapter_tool_unlisted`
- Bug class: A timing result from a closed vendor flow accepted without the policy admitting that tool.
- Evidence: (no mined commit; rule from 6.9, The implementation flow, and 6.15)
- Naive galena (`refuse/src/main.gln`):
```galena
policy { ..std.policy, admit_attested: [] }
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);
```
- Fixtures: the fabric fixture; `lithos.toml` registers the adapter `[adapters.vivado]`; `refuse/carries/impl_result.json` has posture `attested(vivado, 2026.1)`.
- Expected: `P00206 adapter_tool_unlisted`, layer external evidence adapter, emitter `producer`, at `src/main.gln:1:24`.
- Correct galena (`accept/src/main.gln`):
```galena
policy { ..std.policy, admit_attested: [vivado] }
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);
```
- Why better: An attested result is evidence no lithos checker rechecks; admitting it is a written policy decision per tool, never a default.
- Test stanza (`conformance/lithos/P00206_adapter_tool_unlisted__galena/expect.toml`):
```toml
schema = 1
code = "P00206"
slug = "adapter_tool_unlisted"
emitter = "producer"
stage = 0
emitter_stage = 8
[[refuse]]
at = "src/main.gln:1:24"
message_contains = ["vivado", "admit_attested"]
witness = {}
[accept]
allow = []
```
