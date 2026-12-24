### Q07120 region_capability_unknown

Status: current

Rule: `cores(..)` is reserved in v0 (quartzite 24.1a); a region that writes it is `Q07120 region_capability_unknown`, with no nearest suggestion. Fact-slot case (decision N14-L465): the part facet is in `profile/stm32g474.qzf`, as in the Q07119 case.

Refusing side: the shipped facet with `, cores(0)` added to the `region sram1` capability list.

Expected: `Q07120 region_capability_unknown` at `profile/stm32g474.qzf:15:80`.

Fix (`accept/`): drop the `cores(..)` word; a region reached by every core is the v0 form.

Test:
```toml
schema = 1
code = "Q07120"
slug = "region_capability_unknown"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "profile/stm32g474.qzf:15:80"
message_contains = ["cores"]
witness = {}
[accept]
allow = []
```
