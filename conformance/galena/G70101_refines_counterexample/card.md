# A72. `G70101 refines_counterexample`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A72. `G70101 refines_counterexample``.

- Bug class: An implementation that lets `tick` win over `clear`, contradicting its model.
- Evidence: (no mined commit; rule from 6.4, Refutation row)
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
        if tick { c +%= 1; } else if clear { c = 0; }   // tick wins over clear
        count = c;
    }
}
```
- Expected: `G70101 refines_counterexample`, layer galena stage 7 (refinement), emitter `galena`, at `src/main.gln:7:5`.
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
```
- Why better: The refinement monitor runs in every `sim` and `twin(impl)` run, so a test that never mentions the model still refutes the priority bug, with the impl step and the action it failed to take.
