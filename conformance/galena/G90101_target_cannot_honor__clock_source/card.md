# G90101 `target_cannot_honor`, note `clock_source`

Status: stub

Case of `G90101` (lithos 11.11 directory rule 3), decisions GA-62 and GA-63 (D33, D34, ticket ~ZDBBA96). `from: kit.<name>` names no entry of the kit's `clock_sources` (6.7, Clock sources; decision GA-41): the ECP5 `@0` kit has none. The accepted source is the same design on the iCE40UP kit over a board whose part is an iCE40UP (fixture), where `hfosc` is declared.

Refusing source (`refuse/src/main.gln`):
```galena
fabric {
    clocks: { sys: { from: kit.hfosc(div: 4), buffer: .global } },
    reset: { sys_rst: { from: power_on, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```

Expected: `G90101 target_cannot_honor` note `clock_source` at `src/main.gln:2:28` (`kit.hfosc`).

Accepted source (`accept/src/main.gln`):
```galena
fabric {
    clocks: { sys: { from: kit.hfosc(div: 4), buffer: .global } },
    reset: { sys_rst: { from: power_on, sync: sys, stretch: 16cycles } },
    target: lattice.ice40up@0,
}
```

Fixture: a cuprite board whose FPGA part is an iCE40UP5K for the accepted side (a `use cuprite:...` line is then added to both sources); the refusing side keeps an ECP5 board; the board is to be named when the case is written.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the check writes the pair; `at` is the line and column of the token the sketch names. Nothing was run: no galena compiler exists yet.
