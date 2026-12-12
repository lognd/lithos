# A80. `C53706 sense_fact_restated`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A80. `C53706 sense_fact_restated``.

- Bug class: A galena design restating a sense-chain number the board already publishes.
- Evidence: (no mined commit; rule from 6.10, imports rows, and CANON K3)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
carry i_a.t_valid: Register computed_from [] = 2.26us;   // t_valid is a SenseChain field of cuprite:esc_f@r1.i_a
```
- Expected: `C53706 sense_fact_restated`, layer galena stage 7, reader role (cuprite-owned code, CANON K3), emitter `galena`, at `src/main.gln:2:7`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
const t_valid_i_a = board.i_a.t_valid;        // read through the board carry, never authored
```
- Why better: One owner per fact: a sense-chain number authored twice drifts the day the board changes, and the window proof would read the stale copy.
