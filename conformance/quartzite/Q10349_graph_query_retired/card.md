### Q10349 graph_query_retired
Status: current

Rule: retired `graph.*` intrinsic (fix-it writes the equivalent `select`) (quartzite 35.1, 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task console() { }
task motor() { }
run console() every 10ms budget 5us;
run motor() every 10ms budget 5us;
require no_flow: graph.noflow(console, motor);
```
Expected: `Q10349 graph_query_retired` at `src/main.qz:5:18`.

Fix (`accept/`): write the `require` over `select` (35.1).

Corrected by ticket ~C2NSS8F: the source wrote `const assert graph.noflow(..)`, two retired spellings in one statement (`const assert` too, lithos 3.a), which `tools/grammar` refuses as `R10201 syntax_unexpected` at `graph`. The `graph.*` call inside a `require` is the one error mode of this code, and the accept source is the fix-it of lithos 3.a row `const assert graph.noflow(a, b);`.
