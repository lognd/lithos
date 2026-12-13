# A117. `G70111 regfield_range_multiword`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A117. `G70111 regfield_range_multiword``.

- Bug class: A saturating range on a register wider than the bus word, which a word-at-a-time write cannot apply coherently (one half lands before the other is checked).
- Evidence: (no mined commit; rule from 6.8, Range on a multi-word field, decision N14-M228)
- Fixtures: none.
- Naive galena (`refuse/src/main.gln`):
```galena
module lim(bus: Apb3, y: out u64) on sys {
    regmap regs on bus { limit: u64 rw = 0 in 0..=1_000_000; }   // 64 bits on a 32-bit Apb3 word
    y = regs.limit;
}
```
- Expected: `G70111 regfield_range_multiword`, layer galena stage 7 (register map), emitter `galena`, at `src/main.gln:2:26`.
- Correct galena (`accept/src/main.gln`):
```galena
module lim(bus: Apb3, y: out u32) on sys {
    regmap regs on bus { limit: u32 rw = 0 in 0..=1_000_000; }   // one bus word
    y = regs.limit;
}
```
- Why better: A range is applied to the stored value after the byte-lane merge of one write (6.8); a field split over two words has no single write to apply it to, so the build refuses the range instead of clamping a torn value.
- Test stanza (`conformance/galena/G70111_regfield_range_multiword/expect.toml`):
```toml
schema = 1
code = "G70111"
slug = "regfield_range_multiword"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:2:26"
message_contains = ["limit", "in 0..=1_000_000"]
witness = {}
[accept]
allow = []
```
