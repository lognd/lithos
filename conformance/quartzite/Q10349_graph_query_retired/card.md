### Q10349 graph_query_retired
Status: current

Rule: retired `graph.*` intrinsic (fix-it writes the equivalent `select`) (quartzite 35.1, 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task console() { }
task motor() { }
run console() every 10ms budget 5us;
run motor() every 10ms budget 5us;
const assert graph.noflow(console, motor);
```
Expected: `Q10349 graph_query_retired` at `src/main.qz:5:14`.

Fix (`accept/`): write the `require` over `select` (35.1).
