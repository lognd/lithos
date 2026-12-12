# A40. `G20301 param_domain_unbounded`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A40. `G20301 param_domain_unbounded``.

- Bug class: A parameter used in a width with no finite domain, so the body is never checked at its corners.
- Evidence: (no mined commit; rule from 6.2, Parameter domains)
- Naive galena (`refuse/src/main.gln`):
```galena
module lane_select#(n: pos)(sel: int<0..=n - 1>, lanes: [n]u8, q: out u8) on sys {
    q = lanes[sel];
}
```
- Expected: `G20301 param_domain_unbounded`, layer galena stage 2 (parameter domains), emitter `galena`, at `src/main.gln:1:21`.
- Correct galena (`accept/src/main.gln`):
```galena
module lane_select#(n: pos where n in 1..=64)(sel: int<0..=n - 1>, lanes: [n]u8, q: out u8) on sys {
    q = lanes[sel];
}
```
- Why better: A finite `where` domain lets the compiler check the body for every value at definition time (n == 1 included), not only at the instances that happen to exist.
