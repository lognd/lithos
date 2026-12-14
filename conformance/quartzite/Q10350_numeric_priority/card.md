### Q10350 numeric_priority
Status: current

Rule: integer in a priority position (`priority: 3`, `#[priority(..)]`) (quartzite 20.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task ctl() { }
run ctl() every 10ms budget 5us priority: 3;
```
Expected: `Q10350 numeric_priority` at `src/main.qz:2:43`.

Fix (`accept/`): delete the clause: priority is derived (rule 18, 20.1).

Corrected by ticket ~C2NSS8F: the source wrote the attribute form `#[priority(3)]`, which parses, while the code has a grammar.ebnf.md Refusals step-6 row for `priority: <digit>` only, so `tools/grammar` expected a refusal and found none. The registry meaning names both forms; this case uses the `priority: 3` form the step-6 row selects. The attribute form, a CST/AST check, has no case.
