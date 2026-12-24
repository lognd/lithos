### R25502 float_class_implicit
Status: current

Rule: a float whose value class is wider than finite enters `f32` only through `.to(f32, ..)`, `try .check` or a refining `match` (quartzite 9.1 value classes and result class; card B9.3). `sqrt` of a possibly-negative `f32` is `f32 | nan`, so returning it as `f32` is an implicit class conversion; the one fix is the range that proves the domain (`x: f32 in 0..=1e6`, 9.1 Ranges). The `ieee f32` spelling of card B9.3 is not a case source: `ieee` is not a type qualifier of the grammar (grammar.ebnf.md, `qualifier`), so the file would not parse.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn mag(x: f32) -> f32 { sqrt(x) }
```
Expected: `R25502 float_class_implicit` at `src/main.qz:1:25`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn mag(x: f32 in 0..=1e6) -> f32 { sqrt(x) }
```
