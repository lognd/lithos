### A93. `T20103 wave_args_unbound`
- Bug class: Driving a bus with a bare transaction wave whose address and data lanes have no values.
- Evidence: (no mined commit; rule from 6.5, Waves)
- Naive galena (`refuse/src/main.gln`):
```galena
test apb_write for slave runs [sim] {
    drive bus.req: Apb3.write.wave;           // paddr and pwdata lanes unbound
}
```
- Fixtures: the fabric fixture; `slave` is an `inst` of a module with port `bus: Apb3` (as in 6.5).
- Expected: `T20103 wave_args_unbound`, layer test runner (waves), emitter `runner`, at `src/main.gln:2:20`.
- Correct galena (`accept/src/main.gln`):
```galena
test apb_write for slave runs [sim] {
    drive bus.req: Apb3.write(0x400, 1).wave;
}
```
- Why better: An argument-bound lane takes its value from the applied transaction; driving the bare wave would invent the address and data.
- Test stanza (`conformance/lithos/T20103_wave_args_unbound__galena/expect.toml`):
```toml
schema = 1
code = "T20103"
slug = "wave_args_unbound"
emitter = "runner"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:2:20"
message_contains = ["Apb3.write", "paddr"]
witness = {}
[accept]
allow = []
```
