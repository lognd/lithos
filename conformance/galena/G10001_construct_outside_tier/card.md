# A98. `G10001 construct_outside_tier`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A98. `G10001 construct_outside_tier``.

- Bug class: A construct of a later tier (an `inout` interface field, v1) written in a design built at v0.
- Evidence: (no mined commit; rule from 6.15 and 6.10)
- Naive galena (`refuse/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    sda: inout bool { io_standard: .lvcmos33 },                // inout fields are v1
} source "i2c_probe ICD r1";
```
- Expected: `G10001 construct_outside_tier`, layer galena stage 1 (parse, tier gate), emitter `galena`, at `src/main.gln:3:10`.
- Correct galena (`accept/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    sda_in: in bool { io_standard: .lvcmos33 } source "SDA receive, board open-drain buffer",
    sda_pull: out bool { io_standard: .lvcmos33 } source "SDA pull-low enable, board open-drain buffer",
} source "i2c_probe ICD r1";
```
- Why better: A construct is refused at parse with its tier named, never compiled with guessed semantics; the v0 design states the two directions the board buffer provides.
