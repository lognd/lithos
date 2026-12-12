### Q25003 store_trap_under_zero_panic_budget
Status: current

Rule: trap mode from a written int.compound_assign: trap under panic_sites: 0 (quartzite 3.1, 27.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, int.compound_assign: trap }
budget { panic_sites: 0 }
fn sum4(xs: [4]u8) -> u8 { var s: u8 = 0; for i in 0..4 { s += xs[i]; } s }
```
Expected: `Q25003 store_trap_under_zero_panic_budget` at `src/main.qz:3:59`.

Fix (`accept/`): write the store mode at the site, `s +|= xs[i]` (saturating).

Note: The prelude runtime has a `budget_timer`, so `panic_sites: 0` is unreachable (23.2) and `Q68201 panic_site_over_budget` may be reported in both runs (D13).
