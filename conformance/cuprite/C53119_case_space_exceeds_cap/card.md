Status: current

Rule: State axes (7.4, decision N14-C108): the case points of one obligation over state axes, declared axes and unganged part states together, are at most the policy key `cases.max`; above it `C53119 case_space_exceeds_cap` names the three largest factors. The case lowers the cap to 4 with `policy { ..std.policy, cases.max: 4 }`; the row `stack_ok` quantifies `over switch`, the three unganged two-position states `j1.pos`, `j2.pos`, `j3.pos`: 8 points. Only a row that writes `over` is counted (the axes a checker reads for a row without it are not derived; recorded in the cuprite agent notes).

Refused, `C53119 case_space_exceeds_cap`: `require stack_ok: j1.p1.v <= 5V over switch;` (src/board.cup)

Fix: gang the three states in one `axis cells` and write `over cells`: 2 points (src/board.cup)
