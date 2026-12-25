# A89. `G90106 ip_version_unpinned`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A89. `G90106 ip_version_unpinned``.

- Bug class: Importing an IP package with no pinned version.
- Evidence: (no mined commit; rule from 6.4, Versions)
- Naive galena (`refuse/src/main.gln`):
```galena
use dsp_lib.fir;                            // lithos.toml lists dsp_lib with no version
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    inst f = fir#(taps: 16)(x: x, y: y);
}
```
- Fixtures: `refuse/lithos.toml` lists `dsp_lib` without a version; `accept/lithos.toml` pins `dsp_lib = "1.4.2"` and `accept/lithos.lock` holds its hash; `src/main.gln` is unchanged.
- Expected: `G90106 ip_version_unpinned`, layer galena stage 9 (versions), emitter `galena`, at `src/main.gln:1:5`.
- Correct galena (`accept/src/main.gln`):
```galena
use dsp_lib.fir;                            // pinned 1.4.2 in lithos.toml and lithos.lock
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    inst f = fir#(taps: 16)(x: x, y: y);
}
```
- Why better: An imported module elaborates inside the design, so its version is part of what was built; the pin makes the build report name the code that was synthesized.
