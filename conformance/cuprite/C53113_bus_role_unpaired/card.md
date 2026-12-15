Status: current

Rule: Net authoring, v0.5 (7.21 row (2), 7.3a `bus_decl`, decision N14-C15): a `bus` joins the facet `interfaces` groups of one signal proto; each face it names needs a member that plays the counter face (`I2c` pairs `controller` with `target`), else `C53113 bus_role_unpaired`. The case pins cuprite tier 0.5 (`lithos.toml` in both workspaces). The span is the role of the unpaired member (decision N14-C102 gives none for this code; recorded in the cuprite agent notes).

Refused, `C53113 bus_role_unpaired`: `controller: m.i2c1(..)` with no `target` member (src/board.cup)

Fix: add `target: s.i2c(..)` (src/board.cup)
