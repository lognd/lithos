# A78. `G70107 regfield_access_misuse`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A78. `G70107 regfield_access_misuse``.

- Bug class: Logic reading the stored value of a write-only data register.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
module tx(bus: Apb3, q: out u8) on sys {
    regmap regs on bus { data: u8 wo; }
    q = regs.data.value;                      // .value of a wo field
}
```
- Expected: `G70107 regfield_access_misuse`, layer galena stage 7 (register map), emitter `galena`, at `src/main.gln:3:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module tx(bus: Apb3, q: out u8) on sys {
    regmap regs on bus { data: u8 wo; }
    state last: u8 = 0;
    if regs.data.wr { last = regs.data.wr.data; }
    q = last;
}
```
- Why better: The access word fixes which handles exist; a `wo` push register exposes its write strobe and data, so logic cannot read a value software never stores.
