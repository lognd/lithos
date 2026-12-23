Status: current; read by `lithos check` (the carry), not by `cup check` (decision N14-L900)

Rule: E1 (7.5, decision N14-L900): every port of the carried `Interface@1` is named by a net. `cup check` reads no carry and sets `join:E1_fpga_port_set`; `lithos check` joins the carried port set to the `fpga_if` members.

Refused, `C50101 unconnected_pin`: the carry field `spare` that no net names (carries/carries.toml)

Fix: drop `spare` from the carry, or name it in a net (src/board.cup)
