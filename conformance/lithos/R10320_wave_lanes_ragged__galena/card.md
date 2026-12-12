### A94. `R10320 wave_lanes_ragged`
- Bug class: A wave literal whose lanes have different lengths, so lanes disagree about which cycle is which.
- Evidence: (no mined commit; rule from 6.5, Waves)
- Naive galena (`refuse/src/main.gln`):
```galena
proto Strobe {
    cycle {
        faces { fwd: out { go: bool, data: u8 }, back: in { done: bool } }
        transactions { kick(d: u8) }
        wave kick = "go _/~\\_ ; data<-d x=x ; done __/~\\";   // data lane is 3 cycles, the others 5
    }
}
```
- Expected: `R10320 wave_lanes_ragged`, layer parse (waves), emitter `kernel(syntax)`, at `src/main.gln:5:9`.
- Correct galena (`accept/src/main.gln`):
```galena
proto Strobe {
    cycle {
        faces { fwd: out { go: bool, data: u8 }, back: in { done: bool } }
        transactions { kick(d: u8) }
        wave kick = "go _/~\\_ ; data<-d x==.x ; done __/~\\";
    }
}
```
- Why better: One character is one cycle; equal lane lengths are checked by the one lexer every product shares, so the protocol documentation and the checked waveform cannot drift.
- Test stanza (`conformance/lithos/R10320_wave_lanes_ragged__galena/expect.toml`):
```toml
schema = 1
code = "R10320"
slug = "wave_lanes_ragged"
emitter = "kernel(syntax)"
stage = 1
[[refuse]]
at = "src/main.gln:5:9"
message_contains = ["kick", "lane"]
witness = {}
[accept]
allow = []
```
