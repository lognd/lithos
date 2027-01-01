Up: [2. Boundaries](README.md) | Prev: [2.7 Forbidden patterns](2_7_forbidden_patterns.md) | Next: [3. Syntax](../03_syntax/README.md)

# 2.8 Decisions applied

Status: current

The boundary model has no open item. The decisions this chapter applies are listed below with their register ids ([DECISIONS](../../DECISIONS.md)); CANON rows they rest on are cited.

| id | decision | rationale |
|---|---|---|
| Q34 | a production `lot` is attached to a result and recorded in custody; v0 never samples over it | per-serial counting is the `Fit@1.serials` rule of CANON K17 |
| Q53 | no `bitstream_ref` carry; the bitstream is a store blob named in `impl_result`, its sha256 recorded in the release record as `H_bit` | release evidence for an FPGA image without a second transfer mechanism |
| Q62 | the dead-time obligation is the CANON K6b `dead_time` row, derived by cuprite per bridge and proved by the K6a commit owner | one owner for the inequality, one prover for the controller half |
| Q81 | an adapter's finding over an artifact has no door of its own: it is `evidence` on a `require`, enters the authored layer only through `lithos adopt --from adapter.<id>` | keeps the posture order a provenance order |
| Q106 | no `refdes` scheme form; the KiCad comparison matches parts by link UUID, `lithos.path` or the locked reference map (cuprite 7.20) | a scheme form adds a second identity |
| Q230 | the release record counts rows per grade; `--pack` lists every `attested` row | reviewers see every unrechecked row without a second record |
| Q232 | `device_model` is a contract only: firmware register sequences are checked against its actions, guards and invariants; no driver call is generated | one source of truth for the device, no generated API to keep in step |
| Q286 | a value in the wrong dimension is the type spine's ordinary kind mismatch, `R25301 kind_mismatch` (every kind fixes its dimension); no product prints a code of its own for it | the spine already refuses it at every position; one error mode, one code (CANON K30 rule 8) |
| Q420 | `R00810 signature_invalid` covers every signed section, the custody of adopted and sealed carries included | one signature rule |
| Q542 | a proof on a keyworded row is named by CANON K1 (`<prover>:<unit>.proof.<proof name>[.<bridge>].<keyword>[.<arg>]`), so a fluorite demand row needs no `require` name | one id grammar for every proof |
| Q605 | the verb `rebase` is `rebind`; the origin word is `rebound` | the verb keeps values and rebinds a request; "rebase" read as a VCS operation |
| CH2-D1 | the carry kind registry is CANON K8 (Table A of 2.4.4) plus the base kinds of Table B; base kinds follow every K8 rule (hash rule, `computed_from`, `R00803 kind_unregistered`) | CANON K8 and K4 cover the fidelity-ladder and cross-product delta kinds; the base kinds (`board_netlist`, `regmap` companions, producer results) are required by the product specifications |
| CH2-D2 | case-space coordinates are never subject keys; a coordinate that changes a value is a `---request` field; a carry needed once per coordinate value takes the value as a final name segment (`bench_procedure.<rig>`) | CANON K1 admits only `#fit=`; the request carries what the old `#key=` qualifiers carried |
| CH2-D3 | a subject is revisioned only for a cuprite board (`@<rev>`) and a galena target kit (`@<version>`, CANON K1); every other subject is read at its ledger generation | CANON K1 and K60 give revisions only to boards; one-rev coherence (`R26335 rev_incoherent`) already pins the board a program reads |
| CH2-D4 | a bench procedure with firmware has subject `quartzite:<program>` (the board revision comes from the program's `use` line) | the one-rev rule makes the pair unique without a `#fw=` key |
| CH2-D5 | named exports (`require <name>: .. proved_by ..`) and keyworded `Obligation@1` rows both close through `Proof@1`; named exports keep the kernel codes `R26301 export_unproved`, `R26302 export_refuted_or_undergraded`, `R26303 proof_without_export` and `R26309 proof_proposition_mismatch`, keyworded rows the owner codes of CANON K3 | CANON K3 forbids `R26301 export_unproved` only for keyworded rows; the product specifications keep `never_both`, `arbitrated_by`, `battery_life`, `exclusive` as named exports |
| CH2-D6 | in v0 control gains are hand files sealed with `lithos seal` and checked; the producer pack ships in v0.5 | the `feldspar-lti` pack is a v0.5 deliverable |
