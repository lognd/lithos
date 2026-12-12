### A38. `R20201 name_unresolved`
- Bug class: Reading a name that is declared nowhere in scope (a typo of a port name).
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module pass(x: u8, q: out u8) on sys {
    q = x_in;                                 // x_in is declared nowhere
}
```
- Expected: `R20201 name_unresolved`, layer kernel stage 2 (names; galena has no code of its own), emitter `kernel(names)`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module pass(x: u8, q: out u8) on sys {
    q = x;
}
```
- Why better: Names resolve before any kind or width check, so a typo is reported as the typo, not as a cascade of width and domain errors on an unknown node.
- Test stanza (`conformance/lithos/R20201_name_unresolved__galena/expect.toml`):
```toml
schema = 1
code = "R20201"
slug = "name_unresolved"
emitter = "kernel(names)"
stage = 2
[[refuse]]
at = "src/main.gln:2:9"
message_contains = ["x_in"]
witness = {}
[accept]
allow = []
```
