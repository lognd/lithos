Status: current

Rule: Proto rule (7.2, 7.6): ports joined by a mate are faces of one proto kind; an `I2c.controller` face cannot meet a `Power.dc.in` face.

Refused, `C53103 proto_kind_mismatch`: `port out: I2c.controller on vin_hdr.plug(2) { transient: none(because: "bench supply, case fixture"), pins { sda: 1, scl: 2 } }` (src/psu.cup)

Fix: `port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }` (src/psu.cup)
