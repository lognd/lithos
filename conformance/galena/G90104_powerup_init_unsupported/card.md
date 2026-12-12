# A87. `G90104 powerup_init_unsupported`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A87. `G90104 powerup_init_unsupported``.

- Bug class: A register power-up value on a target kit that cannot load initial values at configuration.
- Evidence: (no mined commit; rule from 6.3, `noreset init` row, and 6.7, Target kit)
- Naive galena (`refuse/src/main.gln`):
```galena
module blink(led: out bool) on sys {
    state phase: bool noreset init true;      // needs powerup_init
    phase = not phase;
    led = phase;
}
```
- Fixtures: the fabric fixture with `target:` naming the conformance kit `conformance.no_init@0`, whose kit fact is `powerup_init: unsupported` (a test kit shipped with the conformance suite; both v0 product kits declare `supported`).
- Expected: `G90104 powerup_init_unsupported`, layer galena stage 9 (target kit), emitter `galena`, at `src/main.gln:2:23`.
- Correct galena (`accept/src/main.gln`):
```galena
module blink(led: out bool) on sys {
    state phase: bool = true;                 // reset value, loaded by the domain reset
    phase = not phase;
    led = phase;
}
```
- Why better: Whether a flop starts at its `init` is a kit fact printed in every build report, so a design that depends on it is refused on a kit that cannot honour it.
