### R20201 name_unresolved
Status: current

Rule: an input pin parameter is typed `Pin<PA5>[Input]` or, with no name, `Pin[Input]` (quartzite 5.1, release 2 row R2-07); the pin named in the type is a pin of the board's MCU, and a name that is none is a name that does not resolve. Refuse: `led: Pin<PB9>[Input]`, `R20201 name_unresolved` at the pin name. Accept: `led: Pin<PA5>[Input]`. Layer: quartzite stage 2.

Run by `crates/quartzite/quartzite-front/tests/handles.rs` on the board of `examples/blinky`.
