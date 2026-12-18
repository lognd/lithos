### Q68201 panic_site_over_budget

Status: current

Rule: "The split is total (decision N14-L709): every generated cause of kind 2 is a premise site: the unbound vector, the stack guard, `.release_overrun`, `.budget_overrun`, `.storm(source)`, `.level_stuck(source)`, `.drain_overrun(source)`, `.noreturn_returned` and `.mirror_fault(x)`. v0 has no budget on `premise_sites`; `Q68201 panic_site_over_budget` reads `panic_sites` only." (quartzite 23.2).

The accept side is the point of this case: a `panic_sites: 0` program with an execution-time monitor (the run line's `budget`), the stack guard and a hardware-assumed `reset_system` (its `.noreturn_returned` terminal trap, 3.0) builds, because all three are premise sites. The refuse side adds one site the program chose.

Refusing source (`refuse/src/main.qz`):
```quartzite
budget { panic_sites: 0 }
shared level: u16 = 0;
task t(l: shared u16) { lock l budget 1us { let b: u8 = l.to(u8, .trap); } }
run t(level) every 10ms deadline 10ms budget 5us on .fault -> reset_system;
```
Expected: `Q68201 panic_site_over_budget` at `src/main.qz:3:57` (the `.to(u8, .trap)` conversion, kind 1).

Fix (`accept/`): convert with `.sat` instead of `.trap`; no panic site the program chose remains.

The accept run needs the shipped target profile to state `noreturn assumed(..)` for the reset sequence (3.0), as the G.1 program's `then: reset_system` already does; without it the accept run raises `Q07113 fact_noreturn_assumption_missing` and the case is wrong, not the rule.

Test:
```toml
schema = 1
code = "Q68201"
slug = "panic_site_over_budget"
emitter = "quartzite"
stage = 6
[[refuse]]
at = "src/main.qz:3:57"
message_contains = ["panic_sites"]
witness = {}
[accept]
allow = []
```
