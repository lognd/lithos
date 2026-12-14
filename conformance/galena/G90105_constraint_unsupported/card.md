# A88. `G90105 constraint_unsupported`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A88. `G90105 constraint_unsupported``.

- Bug class: An interface field the board never binds to a pin, so its location line cannot be emitted.
- Evidence: (no mined commit; rule from 6.10 and 6.15, The v0 ECP5 kit)
- Naive galena (`refuse/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    led: out bool { io_standard: .lvcmos33, drive: 8mA },
    led2: out bool { io_standard: .lvcmos33, drive: 8mA },       // pin_map binds no ball to led2
} source "blink ICD r1";
```
- Fixtures: `pin_map` of `cuprite:esc_f@r1` binds `osc` and `led` only.
- Expected: `G90105 constraint_unsupported`, layer galena stage 9 (constraints), emitter `galena`, at `src/main.gln:4:5`.
- Correct galena (`accept/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    led: out bool { io_standard: .lvcmos33, drive: 8mA },
} source "blink ICD r1";
```
- Why better: The ECP5 pin reader ignores lines that name nothing, so the kit checks that every field produced its line; an unbound pin is refused instead of floating.
