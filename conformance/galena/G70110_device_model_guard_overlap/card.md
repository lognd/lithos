# A116. `G70110 device_model_guard_overlap`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A116. `G70110 device_model_guard_overlap``.

- Bug class: A device contract with two register actions that can fire in the same step, so the twin and the firmware checker pick one by declaration order while the hardware does something else.
- Evidence: (no mined commit; rule from 6.4, Vector observables and device-model guards, decision N14-M223)
- Fixtures: none. The module has a regmap and a model, so its model actions leave as the `device_model` carry (6.8, Carries and the firmware view); the case assumes that no further export line is needed (6.10 prints no `carry device_model = ..` spelling).
- Naive galena (`refuse/src/main.gln`):
```galena
module ctr(bus: Apb3, y: out u8) on sys side controller {
    regmap regs on bus { go: bool rw; clr: bool rw; }
    model {
        state n: u8 = 0;
        action inc when regs.go { n = n +% 1; }
        action zero when regs.clr { n = 0; }    // enabled together with inc when go and clr are both set
    }
    impl refines model map { n = c } { state c: u8 = 0; if regs.clr { c = 0; } else if regs.go { c +%= 1; } y = c; }
}
```
- Expected: `G70110 device_model_guard_overlap`, layer galena stage 7 (intent), emitter `galena`, at `src/main.gln:6:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module ctr(bus: Apb3, y: out u8) on sys side controller {
    regmap regs on bus { go: bool rw; clr: bool rw; }
    model {
        state n: u8 = 0;
        action inc when regs.go and not regs.clr { n = n +% 1; }
        action zero when regs.clr { n = 0; }    // clear wins, as in the impl
    }
    impl refines model map { n = c } { state c: u8 = 0; if regs.clr { c = 0; } else if regs.go { c +%= 1; } y = c; }
}
```
- Why better: The exported contract states which action wins, so the quartzite twin and the register-sequence check read the priority the logic implements instead of the order the actions were typed in.
- Test stanza (`conformance/galena/G70110_device_model_guard_overlap/expect.toml`):
```toml
schema = 1
code = "G70110"
slug = "device_model_guard_overlap"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:6:9"
message_contains = ["inc", "zero"]
witness = {}
[accept]
allow = []
```
