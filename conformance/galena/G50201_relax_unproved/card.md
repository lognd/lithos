# A66. `G50201 relax_unproved`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A66. `G50201 relax_unproved``.

- Bug class: A multicycle claim on a path whose source register loads every cycle.
- Evidence: (no mined commit; rule from 6.7, Constraints are derived)
- Naive galena (`refuse/src/main.gln`):
```galena
module divx(a: u16, y: out u16) on sys {
    state div_en: bool = false;
    state acc: u16 = 0;
    state y_q: u16 = 0;
    div_en = not div_en;                      // asserts every other cycle
    acc = a;                                  // loads every cycle
    if div_en { y_q = acc; }
    y = y_q;
    require multicycle(acc -> y_q, 2cycles) when div_en;
}
```
- Expected: `G50201 relax_unproved`, layer galena stage 5 (multicycle claim), emitter `galena`, at `src/main.gln:9:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module divx(a: u16, y: out u16) on sys {
    state div_en: bool = false;
    state acc: u16 = 0;
    state y_q: u16 = 0;
    div_en = not div_en;
    if div_en { acc = a; }
    if div_en { y_q = acc; }
    y = y_q;
    require multicycle(acc -> y_q, 2cycles) when div_en;
}
```
- Why better: A multicycle path is a claim the compiler proves (enable spacing and both ends loading only under it), never a constraint line pasted on trust.
