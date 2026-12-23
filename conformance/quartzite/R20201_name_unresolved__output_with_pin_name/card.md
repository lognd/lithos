### R20201 name_unresolved
Status: current

Rule: a pin parameter is typed `Pin<PA5>[Output]` or, with no name, `Pin[Output]` (quartzite 5.1, release 2 row R2-07); `Output<PA5>` is no type and is a name that does not resolve. Refuse: `led: Output<PA5>`, `R20201 name_unresolved` at the type name. Accept: `led: Pin<PA5>[Output]`. Layer: quartzite stage 2.

Run by `crates/quartzite/quartzite-front/tests/handles.rs` on the board of `examples/blinky`.
