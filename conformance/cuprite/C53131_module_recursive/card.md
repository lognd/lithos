Status: current

Rule: Modules (7.3, decision N14-M246): a module that places itself, directly or through others, is refused, whether or not a board places it.

Refused, `C53131 module_recursive`: `m_a` places `m_b`, which places `m_a` (src/board.cup)

Fix: take one of the two `inst` lines out, so the places-chain ends (src/board.cup)
