# A4. `G30302 event_from_uncommitted`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A4. `G30302 event_from_uncommitted``.

- Bug class: A timer wrap derived by equality against a register the bus can move mid-period.
- Evidence: [A] stnolting/neorv32@51ad829 (`cmp_top <= '1' when cnt = top`: with a runtime-writable TOP set below the running count the compare never fired and the counter ran a full 2^16 wrap).
- Naive galena (`refuse/src/main.gln`):
```galena
module timer(bus: Apb3, top_hit: out event<sys>) on sys {
    regmap regs on bus { top: rw u16; }
    impl { state cnt: u16 wrap = 0; cnt +%= 1; }
    top_hit = cnt == regs.top;                // regs.top writable without a commit
}
```
- Expected: `G30302 event_from_uncommitted`, layer galena stage 3 (events), emitter `galena`, at `src/main.gln:4:15`.
- Correct galena (`accept/src/main.gln`):
```galena
module timer(bus: Apb3, top_hit: out event<sys>) on sys {
    regmap regs on bus { top: rw u16 commit at top_hit; }
    impl { state cnt: u16 wrap = 0; cnt +%= 1; }
    top_hit = cnt == regs.top;                // regs.top loads only at top_hit
}
```
- Why better: Committing the limit at the wrap edge means the compare never sees a limit that moved below the running count.
