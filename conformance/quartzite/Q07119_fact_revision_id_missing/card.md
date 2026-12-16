### Q07119 fact_revision_id_missing
Status: current

Rule: missing fact: `<revision id register | input_settle>` of `<part>` (needed by `startup.identity: check`); add `revision_id { register, field, map }`, `revision_id: unreadable(source: "..")` or `input_settle: <dur>` to `<part>.qzf`, or write `startup.identity: unchecked assumed(..)` (quartzite 16.2). Layer: quartzite stage 0 (fact DB). Decision N14-L465.

A fact case holds its part facet in a profile slot (decision N14-L465; the gap D2 of [DEFECTS_gap1.md](../DEFECTS_gap1.md)). A side's `profile/stm32g474.qzf` replaces the part facet of the case workspace, the ESC example (`examples/bldc_esc`); a side with no `profile/` keeps the shipped one. The refuse profile is the shipped facet with exactly one line removed. The source of a side is the `use` and `policy` lines; the runner follows them with the shipped `runtime` block and `let cause` line.

Refusing source (`refuse/src/main.qz`), over a facet with no `revision_id` line:
```quartzite
use cuprite:esc_a@r1.board_netlist as board;
policy { ..std.policy, startup.identity: check, pins.unused: pull_down, waivers: 0 }
```
Expected: `Q07119 fact_revision_id_missing` at `src/main.qz:2:1`, naming `revision id register` and the part.

Accepted side: the same source over a facet whose `revision_id` line is `revision_id: unreadable(source: "..")`, the fix the message offers; startup then reads the board identity only and the build report prints `identity: board only (revision id unreadable)`.

The input_settle case is Q07119_fact_revision_id_missing__input_settle.
