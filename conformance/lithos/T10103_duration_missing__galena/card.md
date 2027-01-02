### A92. `T10103 duration_missing`
- Bug class: A test with a temporal expectation and nothing that ends the run.
- Evidence: (no mined commit; rule from 6.9, Tests, Run length row)
- Naive galena (`refuse/src/main.gln`):
```galena
module blink(led: out bool) on sys { state t: u4 wrap = 0; t +%= 1; led = t[3:3] == 0b1; }
test toggles for blink runs [sim] {
    expect rises: count(led.rose()) in 1..=10;    // no within, no duration, no finite drive
}
```
- Fixtures: the fabric fixture.
- Expected: `T10103 duration_missing`, layer test runner, emitter `runner`, at `src/main.gln:2:1`.
- Correct galena (`accept/src/main.gln`):
```galena
module blink(led: out bool) on sys { state t: u4 wrap = 0; t +%= 1; led = t[3:3] == 0b1; }
test toggles for blink runs [sim] {
    expect rises: count(led.rose()) in 1..=10 within (100cycles at sys);
}
```
- Why better: A run length is derived from the test text, so a test that could never end, or that a timeout would cut at an arbitrary point, is refused before it runs.
- Test stanza (`conformance/lithos/T10103_duration_missing__galena/expect.toml`):
```toml
schema = 1
code = "T10103"
slug = "duration_missing"
emitter = "runner"
stage = 1
emitter_stage = 6
[[refuse]]
at = "src/main.gln:2:1"
message_contains = ["toggles", "run length"]
witness = {}
[accept]
allow = []
```
