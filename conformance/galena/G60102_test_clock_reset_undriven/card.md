# A68. `G60102 test_clock_reset_undriven`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A68. `G60102 test_clock_reset_undriven``.

- Bug class: A test that runs a clocked module with no clock or reset to drive it.
- Evidence: (no mined commit; rule from 6.9, Tests, Undriven input row)
- Naive galena (`refuse/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { q = not a; }
test inv_t for inv runs [sim] {               // workspace has no fabric: no runner default for sys
    drive a: seq(true, false);
    expect follows: q == false within 1cycles;
}
```
- Fixtures: no fabric file in `refuse/`; `accept/` adds the fabric fixture and keeps `src/main.gln` unchanged.
- Expected: `G60102 test_clock_reset_undriven`, layer galena stage 6 (tests), emitter `galena`, at `src/main.gln:2:1`.
- Correct galena (`accept/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { q = not a; }
test inv_t for inv runs [sim] {               // sys and sys_rst from the fabric fixture
    drive a: seq(true, false);
    expect follows: q == false within 1cycles;
}
```
- Why better: Undriven data inputs hold zero, but a clock or reset is never invented: the test runs on the fabric the design declares or it does not run.
