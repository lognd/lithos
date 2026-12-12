# A43. `G20402 assume_in_impl`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A43. `G20402 assume_in_impl``.

- Bug class: An `assume` written inside logic, letting the design vouch for its own environment.
- Evidence: (no mined commit; rule from 6.5, Immediate checks in logic)
- Naive galena (`refuse/src/main.gln`):
```galena
module lim(x: u8, q: out u8) on sys {
    assume x < 200;                           // an assumption inside logic
    q = x;
}
```
- Expected: `G20402 assume_in_impl`, layer galena stage 2 (properties), emitter `galena`, at `src/main.gln:2:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module lim(x: u8, q: out u8) on sys {
    assert x < 200;                           // an immediate check: simulation and formal evaluate it
    q = x;
}
```
- Why better: An assumption belongs to a property block, where it becomes an obligation on whoever drives the input; inside logic it would silently narrow every proof of the module.
