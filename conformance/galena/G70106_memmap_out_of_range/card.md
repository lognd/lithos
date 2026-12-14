# A77. `G70106 memmap_out_of_range`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A77. `G70106 memmap_out_of_range``.

- Bug class: A block placed past the end of the bus address space.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0xFF0;                   // 0xFF0 + 0x14 exceeds the 12-bit Apb3 address
}
```
- Expected: `G70106 memmap_out_of_range`, layer galena stage 7 (memory map), emitter `galena`, at `src/main.gln:7:5`.
- Correct galena (`accept/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;
}
```
- Why better: The bus proto fixes the address width, so a block that cannot be decoded is refused at placement instead of wrapping onto another block.
