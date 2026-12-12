### Q18208 mutant_survived
Rule: a mutant of the program (bound, comparison or constant) that no test or claim kills (28.5). Layer: quartzite stage 1 (build report of the mutation suite).

Refusing source (`refuse/src/main.qz`):
```quartzite
require i_bound: norm(i_dq) <= 30A observe [i_dq];
suite safety { mutate: [limits, comparisons, constants], kill_min: 100% }    // the fixture's only test drives 10 A
```
Fix (`accept/`): add the fixture test `t_overcurrent` that drives 30.1 A and expects the fault.

Test:
```toml
schema = 1
code = "Q18208"
slug = "mutant_survived"
emitter = "quartzite"
stage = 1
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["i_bound", "30A"]
witness = {}
[accept]
allow = []
```
