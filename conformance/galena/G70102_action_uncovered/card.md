# A73. `G70102 action_uncovered`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A73. `G70102 action_uncovered``.

- Bug class: A model action no test ever fires (the clear path of a counter never exercised).
- Evidence: (no mined commit; rule from 6.4, Generated coverage)
- Naive galena (`refuse/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if clear { c = 0; } else if tick { c +%= 1; }
        count = c;
    }
}
test counts for pulse_count runs [sim] { drive tick: seq(true, true, false); expect two: count == 2 within 3cycles; }
```
- Fixtures: the fabric fixture.
- Expected: `G70102 action_uncovered`, layer galena stage 7 (coverage), emitter `galena`, at `src/main.gln:4:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if clear { c = 0; } else if tick { c +%= 1; }
        count = c;
    }
}
test counts for pulse_count runs [sim] { drive tick: seq(true, true, false, false); drive clear: seq(false, false, false, true); expect zero: count == 0 within 4cycles; }
```
- Why better: The model is the coverage plan: each action is an obligation that is covered, waived with a counted waiver, or open, never a line-coverage percentage.
