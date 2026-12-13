Status: current

Rule: Mate check (7.2, 7.6, decision N14-C84): in a one-face kind with `cross: { tx: rx }` a mated position joins `tx` of one end to `rx` of the other; position 1 joining `tx` to `tx` is two faces of one direction.

Refused, `C53207 mate_role_mismatch`: `mate m1: other.link <-> main.link;` (src/system.cup)

Fix: `port link: Link.node on fx_hdr3.plug(3) { transient: none(because: "bench harness, case fixture"), pins { tx: 2, rx: 1, gnd: 3 } }` (src/boards.cup)
