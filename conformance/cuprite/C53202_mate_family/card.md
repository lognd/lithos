Status: current

Rule: Mate check (7.2): the two halves of a mate are of one connector family; fixture `fx_xt60` is family `fx.xt60`, `vin_hdr` is family `fx.hdr2`.

Refused, `C53202 mate_family`: `port out: Power.dc.out on fx_xt60.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)

Fix: `port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)
