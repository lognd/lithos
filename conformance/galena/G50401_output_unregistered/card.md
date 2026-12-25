# A7. `G50401 output_unregistered`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A7. `G50401 output_unregistered``.

- Bug class: A PWM pin driven by combinational logic.
- Evidence: [A] enjoy-digital/litex@7b5515c and [A] lowRISC/opentitan@86db2898 (combinational PWM outputs glitched at reset or on shared-register writes; both fixed by registering every output).
- Naive galena (`refuse/src/main.gln`):
```galena
module pwm1(duty: fixed<u16, frac: 16>, out_a: out bool) on sys {
    impl { state count: u16 = 0; count +%= 1;
           out_a = count < duty; }           // comparator straight to the pin
}
```
- Expected: `G50401 output_unregistered`, layer galena stage 5 (I/O rules), emitter `galena`, at `src/main.gln:3:12`.
- Correct galena (`accept/src/main.gln`):
```galena
module pwm1(duty: fixed<u16, frac: 16>, out_a: out bool) on sys {
    impl { state count: u16 = 0; count +%= 1;
           state out_q: bool = false; out_q = count < duty; out_a = out_q; }
}
```
- Why better: A registered output cannot glitch between clock edges, which is what a gate driver sees as a spurious pulse.
