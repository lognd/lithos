# 7.9 Facility power

Status: current

Up: [cuprite](README.md) | Prev: [7.8 Port bands and impedance](7_8_port_bands_impedance.md) | Next: [7.10 Inline versus producer](7_10_inline_versus_producer.md)

Facility power is the same port and band model at mains and three-phase scale. Facility power ships behind a pack (`std.facility`), not in the v0 core (decision Q5): the grammar below is v0 grammar, and the facility rule pack and its tables ship as `std.facility`. Rationale: three-phase protection rules are a large, standards-bound surface that most boards never read, and the port and band model needs no change to carry it.

| Fact | Spelling | Use |
|---|---|---|
| voltage kind | `480Vll`, `277Vln`, `120Vrms`, `.to(Vln, .balanced(3))` (chapter 4, 4.3) | a `Vll` bus read where `Vln` is expected is `R25311 voltage_kind_mismatch` |
| grounding scheme | `scheme: .tn_s \| .tn_c_s \| .tt \| .it` on a source port | selects the fault-loop path and which protective rule applies (RCD required under `.tt`, first-fault monitoring under `.it`) |
| configuration | `config: .delta \| .wye` | which voltages exist (`Vln` only under `.wye`) and which loads may connect |
| phase sequence | `seq: .abc \| .acb` on every three-phase port | checked at every mate (`C53204 phase_sequence`) |
| protective device | `part q1: lib.abb.xt2_100 { in: 100A, trip: lib.abb.xt2.tmd_100 }` | the facet carries `icu`, `ics`, `icm` (rated short-circuit making capacity, a peak) and the trip unit's curve; a moulded-case breaker has a trip unit, not an IEC 60898-1 `B`/`C`/`D` class (that is an MCB, whose class curve is a row of a user-supplied pack such as `tables.iec60898_1.c`, decision Q6) |
| trip curve | `Band<s>` over current; the method `q1.trip.clears_below(i, t)` reads the band's upper edge at current `i` and holds when it is at most `t` | coordination: an upstream device's band overlapping a downstream one at any current up to the downstream bus's `i_fault.k3.wc.hi` is `C53404 coordination_overlap`; above the instantaneous threshold a manufacturer selectivity table row is accepted as evidence in place of a curve comparison; a device with no time-current curve and no selectivity row is `unproved: missing_fact trip_curve`, never skipped (decision N14-C190) |
| interrupting rating | `require q1_breaks: q1.icu >= q1.i_fault.k3.wc.hi;` | `C53401 interrupting_rating` with the fault chain as witness |
| making capacity | `require q1_makes: q1.icm >= q1.i_fault.ip.wc.hi;` | `C53401 interrupting_rating` (note `making`): the peak of the first half-cycle, not the RMS breaking current, is what closing onto a fault must survive; when `i_fault.ip` is not available (producer carry absent) the row is `unproved: missing_fact i_fault.ip` and blocks release; it is never skipped (decision N14-C190) |
| prospective fault current | `i_fault` is `auto` on every bus and is a record `{ k3, k1, k2 }` of `Band<A>`: `k3` the three-phase bolted fault with the IEC 60909 voltage factor `c_max` read from the pack (1.1 at low voltage in IEC 60909-0, illustrative; the pack row is authoritative and carries the `source`), `k2` line-to-line, `k1` line-to-earth with `c_min` from the same pack (0.95, illustrative; the pack row is authoritative) and the PE return path in the chain; `ip`, the peak (making) current, from `k3` and the chain X/R with the IEC 60909 factor `kappa` read from the same pack; derived from the `z_src` chain, or carried from a short-circuit producer; it has no authored spelling. A device's `i_fault` is that of the bus at its line terminals | breaking capacity reads `k3.wc.hi`; protection sensitivity and disconnection time read `k1.wc.lo`; the number people get wrong is never typed |
| ampacity and drop | conductor rows from `std.tables` packs (installation method, grouping, ambient) | `C53402 ampacity`, `C53403 voltage_drop` |
| quality | `thd` and `pf` as port bands; `inrush` as `Band<A>` over a time axis | budget and protection checks of 7.8 |

```cuprite
system cell rev a {
    port grid: Ac3ph.out on lib.generic.terminal_block_5p { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }   // the facility source: an .out face on a terminal block
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
    require q1_breaks: panel.q1.icu >= panel.q1.i_fault.k3.wc.hi;
    require q1_makes: panel.q1.icm >= panel.q1.i_fault.ip.wc.hi;
    // q1 feeds the panel bus, a distribution circuit: 5 s in TN under IEC 60364-4-41 411.3.2.3, read from the table
    // (a final circuit at Uo 277 V would read 0.2 s from the same table); the time is never typed
    require q1_disconnects: panel.q1.trip.clears_below(panel.q1.i_fault.k1.wc.lo, tables.iec60364_4_41.t_max(scheme: .tn_s, circuit: .distribution));
    require feeder_drop: panel.x1.v.to(Vln, .balanced(3)).wc.lo >= 240Vln;
}
```

The grid port is an `.out` face on a five-position terminal block (`l1`, `l2`, `l3`, `n`, `pe`: the `pe` position carries the protective conductor, so the `k1` chain has its return path), so `m1` is an ordinary mate (family and gender checked like any other). The worked arithmetic: 480Vll at -10% is 432Vll, which is 249.4Vln at the grid terminal before any drop. The bound is therefore 240Vln (-13.4% of 277Vln), which leaves 9.4V for `z_src` (20..50mohm) and the feeder. A bound of 250Vln would be refuted by the source band alone. A system has no `power_mode` axis of its own (its board modes are the boards'), so the claims here are not quantified `over power_mode`: a system `require` ranges over `mating` and the cases of the boards it contains.

Load flow and short-circuit studies are producers (pandapower, OpenDSS) behind the kernel producer signature (chapter 4, 4.7); they return carries and must refuse input they do not support (an unbalanced IT network a solver cannot model is a `status: failed` carry, never a silent approximation). Harmonic spectra and surge waveforms are likewise producer carries, not inline values. Every table number (ampacity, derating, trip curve) is a capability row with `origin`, `source` and `expires:`; a row with no source cannot enter a proof (`R25903 row_without_source`), and a read after expiry is `R25902 capability_expired`.

