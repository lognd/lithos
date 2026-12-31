Status: current

Rule: An `open_drain` net rests at a level that only a pull gives, and its readers need that level. A net of one pin, kept by its test point (N14-C71), has no reader and owes no pull (7.5 E3).

Refused, `C50302 pull_path_count`: an open-drain output and an input with no pull (src/board.cup)

Fix: the output alone, on a pad. (accept side, src/board.cup)
