# A97. `G30202 pulse_spacing_unsafe`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A97. `G30202 pulse_spacing_unsafe``.

- Bug class: A toggle synchronizer fed by pulses whose spacing nobody proves, so two close pulses merge into one.
- Evidence: (no mined commit; rule from 6.7, `pulse_sync` row)
- Naive galena (`refuse/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group);   // spacing of a port input is not provable
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30202 pulse_spacing_unsafe`, layer galena stage 3 (synchronizers), emitter `galena`, at `src/main.gln:2:14`.
- Correct galena (`accept/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group, min_gap: 5cycles);   // k_min = ceil(2 x 10.0005ns / 4.99975ns) = 5
}
```
- Why better: The spacing a toggle synchronizer needs is computed from both clock bands; it is proved from the source logic or exported as `min_gap` with a named prover (here unproved in isolation, hence the `allow`), never assumed.
