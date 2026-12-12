# A86. `G90103 raw_constraint`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A86. `G90103 raw_constraint``.

- Bug class: A hand-written pin constraint file in the source set.
- Evidence: (no mined commit; rule from 6.7, Constraints are derived, and 6.15)
- Naive galena (`refuse/src/pins.lpf, beside an otherwise valid `src/main.gln``):
```text
LOCATE COMP "led" SITE "A2";
```
- Expected: `G90103 raw_constraint`, layer galena stage 9 (constraints), emitter `galena`, at `src/pins.lpf:1:1`.
- Correct galena (`accept/: the same workspace without `src/pins.lpf``):
```text
// no src/pins.lpf: the led location comes from the cuprite pin_map and the kit emits the LPF line
```
- Why better: Every constraint line is generated from `fabric`, `pin_map` and the crossing primitives, so a pasted line cannot silently disagree with the board.
