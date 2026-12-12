Status: current

Rule: Mate check (7.2): the two halves of a mate complement in gender; two receptacles of family `fx.hdr2` do not mate.

Refused, `C53201 mate_gender`: `port out: Power.dc.out on vin_hdr.receptacle(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)

Fix: `port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)
