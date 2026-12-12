Status: current

Rule: Mate check (7.2): a mated position joins one role on both sides, and never two faces of one direction; the plug maps `vin` to position 2 while the receptacle maps `gnd` there.

Refused, `C53207 mate_role_mismatch`: `port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 2, gnd: 1 } }` (src/psu.cup)

Fix: `port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)
