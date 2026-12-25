### Q07114 pin_netlist_mismatch
Status: current

Rule: `claim` names a pin the `board_netlist` does not wire to that peripheral function (names the pin, the function and the net) (quartzite 5.1a). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a `claim` naming a pin the board_netlist does not wire to that function; the claim argument that names a pin (5.1a) is shown only for `pwm(out: ..)`, whose esc_a pins are all wired correctly, and a wrong gate net there is a different code (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
