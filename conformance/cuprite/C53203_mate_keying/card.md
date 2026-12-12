Status: current

Rule: Mate check (7.2): the keys of the two halves admit each other; fixture `vin_hdr_kb` is key `b`, the `vin_hdr` receptacle admits key `a` only.

Refused, `C53203 mate_keying`: `port out: Power.dc.out on vin_hdr_kb.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)

Fix: `port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)
