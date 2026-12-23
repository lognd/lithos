Status: current

Rule: E10 (7.5, decision N14-L921): targets with no common mode on distinct select nets (`cs4`, `cs5`) are accepted. The bus is not proved: the board is not refused and `join:E10_spi_mode` is on the not-checked list, cleared by the program that owns the bus (quartzite 12.4 reconfigures the controller per part). The refuse side puts both targets on one select net.

Refused, `C51003 bus_mode_mismatch`: one shared select net (src/board.cup).

Fix: a select net per target (the accept side).
