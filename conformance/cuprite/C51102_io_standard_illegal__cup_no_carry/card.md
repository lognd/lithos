Status: current

Rule: E11 (decisions N14-L900, N14-L916): `cup check` has no carry. A board with an `fpga_if` member prints `join:E11_io_standard` on the `not checked` line (with `join:E1_fpga_port_set`) and no `erc:E11`; it never proves the standard. The cli test `fpga_port_alone_with_an_input_sets_the_e1_e2_e11_join_names` runs it.

Expected: see the rule.
