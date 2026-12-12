# A111. `G30111 shared_second_writer`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A111. `G30111 shared_second_writer``.

- Rule: a `shared` register has one writer (6.3). Refuse (fabric fixture; `a`, `b`, `c`, `d` std UART links): line 1 `shared dropped: u16 sat = 0;`, line 2 `a.send -> q1: fifo#(depth: 4) on_full drop(count: dropped) -> b.recv;`, line 3 `c.send -> q2: fifo#(depth: 4) on_full drop(count: dropped) -> d.recv;`. Accept: line 3 counts into a second `shared dropped_q2: u16 sat = 0;`.
