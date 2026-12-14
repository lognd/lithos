### Q34245 loop_bound_hit_unhandled
Rule: a bounded loop in a deadline task whose bound-hit exit is neither handled nor waived (CANON K29). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task solve() {
    var err: A = 1A;
    while err > 1mA bound 16 { err = refine(err); }
}
run solve() every 1ms deadline 1ms budget 50us;
```
Fix (`accept/`): `while err > 1mA bound 16 assumed(benign, because: "converges in 6 steps on the declared range") { .. }`.

Test:
```toml
schema = 1
code = "Q34245"
slug = "loop_bound_hit_unhandled"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["bound 16"]
witness = {}
[accept]
allow = []
```
