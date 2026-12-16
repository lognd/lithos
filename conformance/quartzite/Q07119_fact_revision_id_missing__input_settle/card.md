### Q07119 fact_revision_id_missing
Status: current

Rule: as the case Q07119_fact_revision_id_missing, for the second missing fact: a strap read (the board states `identity: strap(..)`) needs the part's `input_settle` (quartzite 16.2). Decision N14-L465.

Refusing source (`refuse/src/main.qz`), over a facet with no `input_settle` line (`refuse/profile/stm32g474.qzf`):
```quartzite
use cuprite:esc_a@r1.board_netlist as board;
policy { ..std.policy, startup.identity: check, pins.unused: pull_down, waivers: 0 }
```
Expected: `Q07119 fact_revision_id_missing` at `src/main.qz:2:1`, naming `input_settle` and the part. The accepted source is the same over the shipped facet.
