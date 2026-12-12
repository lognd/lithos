# A41. `G22105 width_for_param`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A41. `G22105 width_for_param``.

- Bug class: A width expression that is unrepresentable for one value of its parameter domain.
- Evidence: (no mined commit; rule from 6.2, Parameter domains)
- Naive galena (`refuse/src/main.gln`):
```galena
module low_half#(w: pos where w in 1..=32)(x: i<w>, q: out i<w - 1>) on sys {
    q = x.shr(1).to(i<w - 1>, .sat);
}
```
- Expected: `G22105 width_for_param`, layer galena stage 2 (parameter domains), emitter `galena`, at `src/main.gln:1:60`.
- Correct galena (`accept/src/main.gln`):
```galena
module low_half#(w: pos where w in 2..=32)(x: i<w>, q: out i<w - 1>) on sys {
    q = x.shr(1).to(i<w - 1>, .sat);
}
```
- Why better: `i<0>` does not exist; the domain check names the value (`w = 1`) at which the port type breaks, so the corner is fixed in the declaration instead of discovered by the first user who instantiates it.
