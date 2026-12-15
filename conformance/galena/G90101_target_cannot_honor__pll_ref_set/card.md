# G90101 `target_cannot_honor`, note `pll_ref_set`

Status: stub

Case of `G90101` (lithos 11.11 directory rule 3), decisions GA-62 and GA-63 (D33, D34, ticket ~ZDBBA96). A `pll:` on a board clock whose band is a set of more than one band (a clock generator whose frequency is a cuprite `setting` with a register value source), or on a kit source with `pll_ref: false` (6.7, Clock sources; decision GA-41). The accepted source drops the `pll:` and takes the clock at the hull of the set.

Refusing source (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.gen_clk, pll: 100MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```

Expected: `G90101 target_cannot_honor` note `pll_ref_set` at `src/main.gln:3:43` (`pll:`).

Accepted source (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.gen_clk, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```

Fixture: a cuprite board `esc_f` variant with a `clock` field `gen_clk` bound to a clock generator whose frequency setting admits two bands; to be named when the case is written.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the check writes the pair; `at` is the line and column of the token the sketch names. Nothing was run: no galena compiler exists yet.
