# A46. `G22103 literal_into_encoding`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A46. `G22103 literal_into_encoding``.

- Bug class: A plain literal stored into a Gray-coded register, bypassing the encoding.
- Evidence: (no mined commit; rule from 6.2, Polarity, encoding, validity)
- Naive galena (`refuse/src/main.gln`):
```galena
module gcount(q: out gray<4>) on sys {
    state g: gray<4> = 0;                     // literal into an encoded type
    g = g.next();
    q = g;
}
```
- Expected: `G22103 literal_into_encoding`, layer galena stage 2 (encodings), emitter `galena`, at `src/main.gln:2:24`.
- Correct galena (`accept/src/main.gln`):
```galena
module gcount(q: out gray<4>) on sys {
    state g: gray<4> = gray.encode(0);
    g = g.next();
    q = g;
}
```
- Why better: An encoded value has no literal constructor, so a register that only steps changes one bit per cycle by construction and a raw code never enters it.
