# A75. `G70104 memmap_overlap`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A75. `G70104 memmap_overlap``.

- Bug class: Two placed register blocks whose address ranges intersect.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;
    uart1: Uart base 0x410;                   // uart0 spans 0x400..=0x413
}
```
- Expected: `G70104 memmap_overlap`, layer galena stage 7 (memory map), emitter `galena`, at `src/main.gln:8:5`.
- Correct galena (`accept/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;
    uart1: Uart base 0x500;
}
```
- Why better: Regmaps carry offsets only and the memmap places them, so an overlap is computed from sizes the compiler knows, not discovered as aliased writes on the bench.
