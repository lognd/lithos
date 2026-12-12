### A95. `P00101 producer_input_unsupported`
- Bug class: An all-time property sent to a single-clock bounded model checker on a two-clock subject.
- Evidence: (no mined commit; rule from 6.9, Formal grades, and 6.14 R9)
- Naive galena (`refuse/src/main.gln`):
```galena
crossing module flag_x#(src: domain, dst: domain)(d: bool at src, q: out bool at dst)
    assumed(domain_crossing, because: "board-proven synchronizer", expires: "2027-06-01")
    impl vendor "flag_x";
test flag_t for flag_x runs [sim] { expect follows: always (q or not d); }   // BMC over src and dst
```
- Fixtures: the fabric fixture; `src/flag_x.sv` (the wrapped SV module) beside `src/main.gln`.
- Expected: `P00101 producer_input_unsupported`, layer engine adapter (formal producers), emitter `producer`, at `src/main.gln:4:53`.
- Correct galena (`accept/src/main.gln`):
```galena
crossing module flag_x#(src: domain, dst: domain)(d: bool at src, q: out bool at dst)
    assumed(domain_crossing, because: "board-proven synchronizer", expires: "2027-06-01")
    impl vendor "flag_x";
test flag_t for flag_x runs [sim] { drive d: seq(false, true); expect follows: count(q.rose()) in 1..=1 within (10cycles at dst); }
```
- Why better: A single-clock engine refuses input it cannot model, with the reason, instead of silently checking one clock and reporting the property as holding.
- Test stanza (`conformance/lithos/P00101_producer_input_unsupported__galena/expect.toml`):
```toml
schema = 1
code = "P00101"
slug = "producer_input_unsupported"
emitter = "producer"
stage = 0
emitter_stage = 7
[[refuse]]
at = "src/main.gln:4:53"
message_contains = ["flag_x", "clock"]
witness = {}
[accept]
allow = []
```
