### R26327 widening_unretirable
Status: current

Rule: R26327 widening_unretirable. A `dyn` term retires at `identify(..)` or at `bench(<article scope>)` on the real article (CANON K10). The scopes a workspace may name are declared in the root `lithos.toml` `[bench_scopes]` table (`name = "article"` or `"rig"`, lithos 10.2); a scope that is not declared is refused (decision N14-L503, fail closed): the front cannot tell an article from a rig.

Refusing source (`refuse/src/main.qz`, no `[bench_scopes]` table):
```quartzite
unmodelled dyn_eps { d: dyn on v = band(1us..=2us) source("dyno run") retire: bench(dyno) }
```
Fix (`accept/`, the same line and a manifest that declares the scope an article):
```toml
[bench_scopes]
dyno = "article"
```
