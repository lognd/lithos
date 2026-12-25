# A8. `G60401 range_unprovable`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A8. `G60401 range_unprovable``.

- Bug class: A fixed-point accumulator whose range cannot be proved at its declared width.
- Evidence: [A] chmousset/hmmc@51fbd17 (a float-to-fixed range formula was wrong and was corrected with added asserts; Q-format range bookkeeping by hand fails).
- Naive galena (`refuse/src/main.gln`):
```galena
module integ(e: fixed<i15, frac: 12>, step_done: event<sys>, y: out fixed<i16, frac: 12>) on sys side controller {
    model { state acc: fixed<i16, frac: 12> = 0; action step when step_done { acc = acc + e; } }   // unbounded sum
}
```
- Expected: `G60401 range_unprovable`, layer galena stage 6 (interval widths), emitter `galena`, at `src/main.gln:2:79`.
- Correct galena (`accept/src/main.gln`):
```galena
module integ(e: fixed<i15, frac: 12>, step_done: event<sys>, y: out fixed<i16, frac: 12>) on sys side controller {
    model { state acc: fixed<i16, frac: 12> = 0 sat(-8.0, 8.0); action step when step_done { acc = (acc + e).to(fixed<i16, frac: 12>, .sat, .trunc); } }
}
```
- Why better: The width is either proved from intervals or the compiler names the sufficient width; nothing is guessed.
