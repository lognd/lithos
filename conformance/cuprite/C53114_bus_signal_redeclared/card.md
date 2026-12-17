Status: current

Rule: Net authoring, v0.5 (7.21 row (2), decision N14-C102 U6): a `bus` derives one net `<bus>.<signal>` per proto signal; a member of a hand `net` that the `bus` already places on a derived net is `C53114 bus_signal_redeclared`, spanning that member. The case pins cuprite tier 0.5 (`lithos.toml` in both workspaces).

Refused, `C53114 bus_signal_redeclared`: `net sda_raw: open_drain { m.sda pull(up), s.sda }` while `bus i2c_main` places `m.sda` on `i2c_main.sda` (src/board.cup)

Fix: `} except [sda];` on the `bus` line (src/board.cup)
