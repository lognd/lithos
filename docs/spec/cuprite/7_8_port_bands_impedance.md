# 7.8 Port bands and impedance

Status: current

Up: [cuprite](README.md) | Prev: [7.7 Reference layer](7_7_reference_layer.md) | Next: [7.9 Facility power](7_9_facility_power.md)

Every power and signal port carries Thevenin bands (a source modelled as one voltage behind one resistance) in its electrical layer: `v_oc: Band<V>` (open-circuit voltage), `z_src: Band<Z>` (source impedance) and `z_in: Band<Z>` (input impedance), each `Band<Z>` complex, affine in its sources and indexed by frequency over a declared support (chapter 4, 4.3). A band the proto requires and the port omits is `unproved: missing_fact`. One check family covers five questions that tools usually split:

| Question | Computed from | Claim form |
|---|---|---|
| Voltage drop | `v_oc` minus the load current band through the `z_src` chain (source, harness conductors, connector contacts) at DC | `port.v` lies inside the load port's `v_in` range (the accepted terminal voltage under load; `v_oc` of a `.in` port is the accepted open-circuit range of the mating source, and `v_in` defaults to it when omitted) at every corner; `port.v` is the derived terminal voltage under load (an accessor, never authored: `v_oc` less the load current through the `z_src` chain), the value `require` reads for a drop bound; the current has the same split: `port.i_draw` is the derived current band a `.in` port carries per power mode (an accessor, never authored, read by `run_draw` and the energy ledger) and must lie inside the authored allowance `i`; it is evaluated per time segment of the load current band, so a port with an `inrush` band has `.v.during(steady)` and `.v.during(inrush)` and a bare `.v` is the steady segment; else `C53403 voltage_drop` with the chain as witness |
| Fault current | `v_oc` over the `z_src` chain plus the fault impedance, at the declared frequency | `i_fault` is derived, never authored (7.9) |
| Inrush | the load's `inrush: Band<A>` over a time axis against the source current limit and every protective device's trip curve | `C53405 inrush_trip` when a curve can trip inside the inrush band |
| Match | reflection from `z_src` and `z_in` (or a cable `z0`, `z_diff`) over the proto's frequency support | `C53206 z_mismatch` at a mate; `require` bounds at a port |
| PDN | the rail's `z_src` seen by a load over frequency against `dv_allowed / di_step` | `require pdn: v3v3.z_src.over(1kHz..=10MHz).max <= 50mohm;` (v1, 7.21) |

```cuprite
port rf_out: Signal.out on lib.amphenol.sma_edge { kind: rf, z_src: 45ohm..=55ohm @ 900MHz..=930MHz }
require match: rf_out.return_loss(over: 900MHz..=930MHz, z_ref: 50ohm) >= 15dB;
```

Comparing a band at `60Hz` with one over `1MHz..=100MHz` is `R25312 impedance_band_mismatch`; the fix is to compare over a shared support, read `.at(f)` at a point, or reduce a range explicitly with `.over(range).max` (or `.min`). Unit prefixes are case-sensitive (`mohm` milli, `Mohm` mega; chapter 4, 4.3). These bands also feed `pcb_intent` (7.14): a port's `z_src` and its cable's `z_diff` become derived impedance rows, so the old hand-written impedance target is gone.

