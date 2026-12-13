Status: current

Rule: E3 pull paths (7.3 `af`, decision N14-C81): a member bound to a peripheral input row with the suffix `pull(up)` counts the facet internal pull as `gpio.in_pu` does; bound `as usart1.rx` alone the open-drain net has no pull path.

Refused, `C50302 pull_path_count`: `net lin_rx: open_drain { u3.o, u2.pa10 as usart1.rx }` (src/board.cup)

Fix: `net lin_rx: open_drain { u3.o, u2.pa10 as usart1.rx pull(up) }` (src/board.cup)
