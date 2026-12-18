### R26327 widening_unretirable
Status: current

Rule: R26327 widening_unretirable. A rig closes nothing on the plant (CANON K10): a `dyn` term with `retire: bench(<rig scope>)` is refused, where the scope is declared `rig` in `[bench_scopes]` (decision N14-L504).

Refusing source (`refuse/src/main.qz`, with `dyno = "rig"` in `refuse/bench_scopes.toml`):
```quartzite
unmodelled dyn_eps { d: dyn on v = band(1us..=2us) source("dyno run") retire: bench(dyno) }
```
Fix (`accept/`): declare the scope the real article, `dyno = "article"`, because the bench ran on the real article.
