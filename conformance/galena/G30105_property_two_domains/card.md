# A55. `G30105 property_two_domains`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A55. `G30105 property_two_domains``.

- Bug class: A property that reads signals of two clock domains in one temporal step.
- Evidence: (no mined commit; rule from 6.5, Single-domain properties)
- Naive galena (`refuse/src/main.gln`):
```galena
module flags(a: bool at cap, b: bool, q: out bool) on sys {
    q = b;
    require no_glitch: always (a and b) implies q;   // a at cap, b and q at sys
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30105 property_two_domains`, layer galena stage 3 (properties), emitter `galena`, at `src/main.gln:3:13`.
- Correct galena (`accept/src/main.gln`):
```galena
module flags(a: bool at cap, b: bool, q: out bool) on sys {
    q = b;
    let a_s = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
    require no_glitch: always (a_s and b) implies q;
}
```
- Why better: Temporal operators count cycles of one domain; a property about a crossing is written over the synchronized side, where it has a meaning.
