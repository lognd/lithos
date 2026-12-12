Status: current

Rule: Provisioning (7.3, decision Q23): the option word read back from a unit equals `board_netlist.boot`; raised by the provisioning tool from v0.5 on the read-back record, never by `lithos check`. The read-back record is the fixture carry `provision_readback`.

Refused, `C53106 boot_bits_mismatch`: `provision_readback = { board = "cuprite:t@a", unit = "SN0001", option_word = { nSWBOOT0 = 1, nBOOT0 = 1 } }` (carries/carries.toml)

Fix: `provision_readback = { board = "cuprite:t@a", unit = "SN0001", option_word = { nSWBOOT0 = 0, nBOOT0 = 1 } }` (carries/carries.toml)
