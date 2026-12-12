### A91. `R26306 unspecified_at_release`
- Bug class: A module with a model and no implementation that refines it, released as if built.
- Evidence: (no mined commit; rule from 6.4, When a model is required, and the kernel grade `unspecified`)
- Naive galena (`refuse/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
}
```
- Fixtures: the case runs `lithos check --release --format json`.
- Expected: `R26306 unspecified_at_release`, layer kernel release check, emitter `kernel(ledger_join)`, at `src/main.gln:1:8`.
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
- Why better: A spec with no design behind it grades `unspecified`, the lowest grade, and a release refuses it, so an intent never ships as hardware.
- Test stanza (`conformance/lithos/R26306_unspecified_at_release__galena/expect.toml`):
```toml
schema = 1
code = "R26306"
slug = "unspecified_at_release"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 7
[[refuse]]
at = "src/main.gln:1:8"
message_contains = ["pulse_count", "unspecified"]
witness = {}
[accept]
allow = ["G70102"]
```
