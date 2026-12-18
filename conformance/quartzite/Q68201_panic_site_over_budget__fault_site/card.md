### Q68201 panic_site_over_budget

Status: current

Rule: "Every kind-1 site, every `fault(c)` site and every unproved `unreachable` counts toward `budget { panic_sites: n }`; every kind-2 site counts toward `premise_sites` (below), never toward `panic_sites`; kind 3 counts in neither." (quartzite 23.2, decision N14-L709). A `fault(c)` site is a site the program chose, so it counts under `panic_sites: 0`.

Refusing source (`refuse/src/main.qz`):
```quartzite
budget { panic_sites: 0 }
task t() { fault(.dma_transfer); }
run t() every 10ms deadline 10ms budget 5us on .fault -> reset_system;
```
Expected: `Q68201 panic_site_over_budget` at `src/main.qz:2:12` (the `fault(c)` call).

Fix (`accept/`): remove the `fault(c)` call. The run line's budget monitor, the stack guard and the hardware-assumed `reset_system` stay: they are premise sites and are not counted.

Test:
```toml
schema = 1
code = "Q68201"
slug = "panic_site_over_budget"
emitter = "quartzite"
stage = 6
[[refuse]]
at = "src/main.qz:2:12"
message_contains = ["panic_sites"]
witness = {}
[accept]
allow = []
```
