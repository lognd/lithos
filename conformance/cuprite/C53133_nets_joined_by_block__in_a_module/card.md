Status: current

Rule: The rules of a wire are read scope by scope (7.3): in `pair` the nets `m` and `n` are apart and `link` joins them, wherever `pair` is placed. That the board puts both on one net does not repair the module.

Refused, `C53133 nets_joined_by_block`: `net n: inherited { l.b.sig, q.sig }` (src/board.cup)

Fix: one net `m` in `pair`. (accept side, src/board.cup)
