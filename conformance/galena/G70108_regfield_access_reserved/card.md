# A79. `G70108 regfield_access_reserved`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A79. `G70108 regfield_access_reserved``.

- Bug class: A soft-block field using an access word galena has no lowering for.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
layout Irq: u32 { kick: bool w1s, _: u31 }
module irqs(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { irq: rw Irq; }
    q = regs.irq.kick.value;
}
```
- Expected: `G70108 regfield_access_reserved`, layer galena stage 7 (register map), emitter `galena`, at `src/main.gln:1:30`.
- Correct galena (`accept/src/main.gln`):
```galena
layout Irq: u32 { kick: bool w1c, _: u31 }
module irqs(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { irq: rw Irq; }
    regs.irq.kick.hw_set(false);
    q = regs.irq.kick.value;
}
```
- Why better: Only the access words galena can lower are legal on a soft block, so the C header, the SVD export and the hardware agree on what a write does.
