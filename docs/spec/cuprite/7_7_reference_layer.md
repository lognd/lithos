# 7.7 Reference layer

A part whose facet class is `net_tie` joins two references only as the `at` site of a `bond` (`bond gnd -> agnd at nt1;`), its two pins in the member lists of the two references it joins and in no other net; or it is a Kelvin tie ([7.5](7_5_erc_obligations.md), Kelvin connection; decision N14-C26): one pin on a net that holds only that pin and the sense path of one amplifier input of a `shunt` stage, the other on the net of the shunt terminal it senses, and no `bond`. A `net_tie` part that no `bond` names and that is no Kelvin tie is `C53306 net_tie_without_bond`.

Up: [cuprite](README.md) | Prev: [7.6 Interface protos](7_6_interface_protos.md) | Next: [7.8 Port bands and impedance](7_8_port_bands_impedance.md)

Grounding, shielding and isolation are declared edges, not net-name conventions (chapter 3, 3.7; chapter 4, 4.9, Electrical reference layer).

| Form | Meaning |
|---|---|
| `ground gnd { .. }`, `ref chassis: chassis;`, `ref pe: pe;`, a cable `shield` conductor | reference nodes of four distinct roles: `ground` (signal return), `pe` (protective earth), `chassis` (metal), `shield` (cable or can screen); never merged implicitly |
| `bond a -> b at x;` | the only join between two references, at a named part or feature (`mh1` mounting hole, a `net_tie`, a star point); the board or system it sits in is the site |
| `terminate s at p -> r, at q -> open(because: "..");` | one statement per shield, stating each end: bonded to a reference at a port, or `open` with a reason; a shield end with no statement is `C53303 unterminated_shield`; this is a shield termination, the bond of a shield end to a reference, not a line-termination resistor, which is a part |
| `barrier iso1 { sides: [gnd, gnd_iso], v_work: 250Vrms, v_peak: 400Vpk, f: 50Hz..=60Hz, v_test: 3000Vrms for 60s, grade: .reinforced, ov_category: .ii, material_group: .iiia, coating: .none, parts: [u5, t1] }` | an isolation boundary between two references, crossed only by the listed parts; `v_work` (RMS) and `v_peak` with its frequency, the insulation `grade` (`.functional`, `.basic`, `.supplementary`, `.reinforced`), the overvoltage category, the material group (from CTI, the comparative tracking index) and the `coating` (`.none`, `.soldermask`, `.conformal(<spec>)`) are all required with no default, because the creepage and clearance tables key on every one of them (the field set follows the inputs of the IEC 60664-1 and IEC 62368-1 insulation-coordination tables, illustrative; the pack row is authoritative, and the numbers themselves come only from a user-supplied pack, decision Q6) |
| `assume(reference_loop, because: "..", expires: "..");` | the statement waiver (chapter 3) of a printed reference loop, its `because` naming the conductors that close it; counted like every waiver, and `expires` is required (omitting it is an error, lithos 4.6) |

The checks:

| Check | Refusal |
|---|---|
| a shield terminated to a `ground` (signal) ref instead of `chassis` or `pe` | `C53301 shield_on_signal_ref` |
| two distinct bond paths between the same pair of references (a ground loop, a shield bonded at both ends through two chassis bonds) | `C53302 reference_loop`, printing the loop as a path of bonds and conductors, unless `assume(reference_loop, ..)` covers it |
| a net, part or bond joins both sides of a barrier outside its listed parts | `C53304 barrier_crossed` |
| barrier creepage and clearance | read the barrier's `grade`, `ov_category`, `material_group`, `coating`, `v_work`, `v_peak` and `f` (above), the pollution degree `pd` and `altitude` of hematite's `mech_intent`, and the conductor-to-chassis distances of its `mounts.<datum>.spacing_to_chassis` (`MechIntent@1`, CANON K44), against a user-supplied `std.tables` pack (decision Q6); a missing barrier field is `unproved: missing_fact`. cuprite reads `mech_intent` from v0.5 (CANON K4, K44), so in v0 every barrier creepage and clearance row reads `unproved: mechanical` and blocks release of a board with a barrier (decision Q279); from v0.5 the row reads the creepage at `pd` against `spacing_to_chassis` as an `Obligation@1` row `proved_by cuprite:<board>`, and missing hematite evidence is `unproved: mechanical`. Spacing between ordinary nets under `clearance_standard: tables.ipc2221b.b2` (7.14) is a design rule for functional insulation, not a safety proof: a barrier claim never closes from an IPC-2221 row |
| a `bond .. at x` whose hematite mounting datum is not conductive (`mech_intent.mounts.<x>.conductive` false: an anodized or painted face) | `C53305 bond_on_insulated_finish` (v0.5, read from `mech_intent`, CANON K44); fix: mask the finish at the bond face, or move the bond |

Rationale for Q279: in v0 no hematite carry crosses to cuprite (`mech_intent` is recorded, not read), so a barrier whose safety rests on a distance to the enclosure cannot be proved; refusing it is the honest outcome, and v0.5 closes it through the `mech_intent` rows hematite already publishes.

There is no single system-wide ground: each board's grounds, the chassis, PE and every shield stay distinct nodes so that the loops this layer exists to show are visible. The `refs` view (7.16) draws every reference, every bond and every termination, with each loop highlighted. What this layer proves is reference topology: bonds, shield terminations, loops, barriers and port bands, each checked, refuted or `unproved`, never advisory. It does not prove emissions or immunity: those depend on loop area, `dv/dt`, filter attenuation and layout, none of which cuprite models (7.14), so an emissions or immunity requirement is a `test`-tagged row of a compliance pack (7.5) that closes only on bench evidence, and a board with a clean `refs` view has proved its grounding scheme, not its EMC compliance.
