# A105. `G30205 gray_not_single_step`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A105. `G30205 gray_not_single_step``.

- Rule: a `gray_sync` input only steps (6.7). Refuse: `state p: gray<4> = gray.encode(0); p = gray.encode(wr + burst);` then `gray_sync#(stages: 2, dst: cap)(p, reset: dst)`. Accept: `p = p.next();` under the write strobe.
