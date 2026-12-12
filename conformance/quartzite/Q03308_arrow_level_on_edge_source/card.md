### Q03308 arrow_level_on_edge_source
Status: current

Rule: level user on a net driven by an edge-only generator (the other direction of `Q03307 arrow_edge_on_level_source`; netlist and part check) (quartzite 22.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a level user wired to an edge-only generator, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
