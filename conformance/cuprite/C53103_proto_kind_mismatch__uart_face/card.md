Status: current

Rule: Proto rule (7.6, decision N14-C61): a mate joins complementary faces of one kind; two `Uart.dte` faces do not mate (one side is `Uart.dce`).

Refused, `C53103 proto_kind_mismatch`: `mate m1: probe.uart <-> main.uart;` (src/system.cup)

Fix: `port uart: Uart.dce on fx_hdr3.plug(3) { transient: none(because: "bench supply, case fixture"), pins { txd: 1, rxd: 2, gnd: 3 } }` (src/dbg.cup)
