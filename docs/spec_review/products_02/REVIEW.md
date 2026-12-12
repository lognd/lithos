# Spec review: galena, hematite, fluorite (toolchain 0.2 products)

Status: current

Ticket ~J5JZPZQ. Reviewed 2026-12-12 against docs/spec/ as landed (handoff r51).
Up: [index](README.md)

## 0. Scope and honesty

- Slice: docs/spec/galena/, docs/spec/hematite/, docs/spec/fluorite/ (1.63 MB). Not read end to end.
  Read in full: galena 6.8, 6.10; hematite 11 (11.1 -- 11.10); fluorite 6 (6.1 -- 6.4); lithos 14.6;
  cuprite 7.3 `mech`, 7.6; quartzite 17.2a, App G G.1b. Everything else was probed by targeted search
  on the cross-product contracts (carry schemas, ids, `#fit`, provers, codes, tiers).
- Not reviewed: galena 6.2 -- 6.7, 6.9, 6.11 -- 6.16 body text; hematite 1 -- 10, 12 -- 19; fluorite 1 -- 5,
  7 -- 13; the three CARDS.md files except the one card cited below. No gate script was run
  (not delivered). No card was executed (no tool exists).
- Rule applied: handoff section 3 (scenario or it is not a finding; prefer deletion). Items in
  docs/notes/KNOWN_GAPS_r51.md are not repeated.
- Result: S0 = 0, S1 = 4, S2 = 2. All four S1 are cross-product; F1, F3 and F4 touch what 0.1 ships
  (regolith `#fit` resolution, quartzite 17.2a, cuprite 7.6 / `pin_map`).
- Probed and found consistent (no finding): `temp_assumed` / `drive_limit` bounds (cuprite 7.3,
  CANON K8, fluorite 6.1); `part_temp` row and proof ids (hematite 11.5, CANON K1, K45);
  `speed_sync` (fluorite 6.1, quartzite 12.7, 39.5); `Conductances@1`, `MassProps@1`, `BoardMech@1`
  field lists (CANON K44 vs cuprite 7.3 vs hematite 11.8); `std.mech` shipping in 0.2 while quartzite
  s40 is v0.5; slice 1 handling of the absent 0.2 provers (rows stay open, IP-6 fixture carry);
  unit symbols used by fluorite examples (`kdPa`, `L/s`, `W/K`) against registry/units.tsv.

## 1. S1 findings

### F1 (S1, contradiction; kernel 0.1) -- pre-fit `#fit` generation is 0 for cuprite and hematite, 1 for fluorite

Texts:
- CANON K1: "the ledger generation n of that carry [`<subject>.fit`] is what a read site's `#fit=n`
  names"; CANON K8 `fit` row: "the kernel writes `#fit=n+1`".
- Pre-fit subjects pinned at 0: lithos 14.5 l.103 `plant drive = cuprite:esc_a.drive_a#fit=0`;
  hematite 11.6 "publishes `hematite:<assembly>.rotor.dynamics#fit=0`"; hematite 15.6; IP-6.
- Pre-fit subject pinned at 1: CANON K64 "Generation 1 is the export derived from the package row
  and the field bands before any fit; the first `identify(spin_down)` fit writes generation 2";
  fluorite 4.4, 8.1 ("no `Fit@1` yet ... `#fit=1`, the first generation"), 8.5; cuprite 7.19 l.390.

Scenario: the 0.2 tour. Cuprite 7.19 `compose load = fluorite:chiller_loop.p1.dynamics#fit=1;`
with no `Fit@1` on the ledger for `fluorite:chiller_loop.p1.dynamics.fit`. The 0.1 kernel resolves
`#fit=n` as K1 says (generation n of the `.fit` carry; 0 = none yet, as slice 1 exercises for
`drive_a#fit=0` and `rotor.dynamics#fit=0`). Generation 1 does not exist, so the compose line does
not resolve. After the first `identify(spin_down)` the kernel writes `n+1` = 1; fluorite and K64
say 2, so every pin in fluorite 8.1 / 8.5 and cuprite 7.19 is off by one the other way. Making the
tour pass needs a per-owner generation base in `regolith` (rework of the 0.1 `#fit` resolver and
`identify` writer) or a spec edit.

Minimal edit (make fluorite 0-based; 9 sites, no rule added):
- lithos/registry/CANON.md K64 (l.398):
  old: `Generation 1 is the export derived from the package row and the field bands before any fit; the first `identify(spin_down)` fit writes generation 2.`
  new: `Generation 0 is the export derived from the package row and the field bands before any fit; the first `identify(spin_down)` fit writes generation 1.`
- fluorite/FLUORITE_SPEC.md 4.4 (l.383):
  old: `Generation 1 of a pump `dynamics` subject is the export derived from the package row and the field bands before any fit; the first `identify(spin_down)` fit writes generation 2 (CANON K64).`
  new: same sentence with `Generation 0` and `writes generation 1`.
- fluorite/FLUORITE_SPEC_part2.md 8.1 (l.429):
  old: `fluorite:chiller_loop.p1.dynamics#fit=1;`, the first generation` ... `fit writes `#fit=2``
  new: `fluorite:chiller_loop.p1.dynamics#fit=0;`, the pre-fit generation` ... `fit writes `#fit=1``
- fluorite/FLUORITE_SPEC_part2.md 8.5 (l.619):
  old: `fluorite:twin_pump.p2.dynamics#fit=1` (the first generation)`
  new: `fluorite:twin_pump.p2.dynamics#fit=0` (the pre-fit generation)`
- `fluorite:chiller_loop.p1.dynamics#fit=1` -> `#fit=0` in: cuprite/7_19_complete_example.md l.390,
  cuprite/7_13_spice_as_producer.md l.47, lithos/14_implementation_plan/14_5_first_vertical_slice.md
  l.66, DECISIONS.md R3-D22 (l.1087).
- fluorite/cards/CARDS.md l.319: `fluorite:loop.p1.dynamics#fit=1` -> `#fit=0` (context of that card
  line not checked; verify before applying).
Not touched: lithos 2.4 l.12 (`fluorite:loop.pump_a.dynamics#fit=1` is a form example, legal either
way). The opposite direction (cuprite and hematite 1-based) touches slice 1 and IP-6: rejected.

### F2 (S1, unimplementable rule / missing owner) -- `H51601 material_row_split` has no fluorite side

Texts: hematite 11.9: "the material row hematite reads for a part and every material row a fluorite
carry records for a node standing for that part MUST be the same `(package@hash, row_id)`, else
`H51601 material_row_split` (owner hematite, emitter kernel ledger join)". H-D80: "decided from the
material rows fluorite carries record per node". Tier v0 (hematite 14.1).
The fluorite specification contains neither `material_row`, `std.materials`, `Material@1` nor
`H51601 material_row_split` (0 hits in FLUORITE_SPEC*.md). `ThermalResult@1` is `per state { nodes: {id: Band<degC>},
edges, sens }` (fluorite 6.1, CANON K62); no fluorite carry has a per-node material field.

Scenario: implement fluorite and the ledger join from the spec. No fluorite carry records a
material row, so the join has nothing to compare and `H51601 material_row_split` can never fire. Its conformance card
(hematite CARDS l.2147) fakes the input with
`thermal_result_cool_t = { nodes = { blk = { material_row = ".." } } }`, which is not
`ThermalResult@1` (no state level; a node maps to a band): the carry reader of a conforming
toolchain refuses the fixture, so the v0 case cannot run as written.

Minimal edit (narrow; the split cannot arise while fluorite reads no material row -- it takes `c`
from `MassProps@1` and `g` from `Conductances@1`, both hematite's):
- hematite/HEMATITE_SPEC.md 11.9, delete from the second bullet:
  old: ` One record per part across products is a ledger-join check: the material row hematite reads for a part and every material row a fluorite carry records for a node standing for that part MUST be the same `(package@hash, row_id)`, else `H51601 material_row_split` (owner hematite, emitter kernel ledger join).`
  new: ` One record per part across products (`H51601 material_row_split`, kernel ledger join) is v0.5: no fluorite v0 carry records a material row.`
- hematite/HEMATITE_SPEC_part2.md 14.1 row `H51601 material_row_split`: tier `v0` -> `v0.5`; CODES.md row likewise;
  the card becomes a stub (`uncased`) until a fluorite schema field exists; hematite 16.1 gains the
  row under v0.5. CANON K39 l.314 "(`H51601 material_row_split`)" gains "(v0.5)".
- Decision row amends H-D80.

### F3 (S1, missing owner; quartzite 0.1) -- no rule says how firmware reaches a galena `regmap` from another chip

Texts:
- galena 6.8 l.89: "Quartzite imports `use galena:top.memmap as soc;` and gets typed register
  access at each base". l.90: "That access is MMIO: it holds only for firmware running on the bus
  the map is placed on. Firmware on another chip that reaches the map through a bridge ... uses the
  attached form, `let soc = soc_map.attach(link: uart, speaks: UartRegbridge.txn);` ... every
  operation returns `T!E` and takes a `within d` bound ... (the attached form belongs to the
  quartzite import layer, quartzite s16)".
- quartzite: `attach(` 0 hits; a galena `memmap` import 0 hits (the only `memmap` in quartzite is
  `Q88002 placement_region_overlap`, the profile memmap). 17.2a defines only
  `use galena:<top>.regmap as <name>;` and says "every operation of 17.1 applies".
- quartzite App G G.1b / galena 6.11.2 / cuprite 7.19 `esc_f`: the MCU is "bus master of `regs`
  through the SPI register link" (a second chip), and the program writes
  `regs.refs.write(..)`, `regs.enable := .enabled`, `regs.brake_duty := ..` in plain MMIO form:
  no SPI take, no link, no `within`, no error path.

Scenario: slice 2 (`examples/slice2_f/`, 0.2 exit criterion: `esc_f` "checked and built"). `qz build`
of the G.1b program must lower `regs.brake_duty := ..` inside `task regen` (period 20 us, budget
4 us). By galena 6.8 the MMIO form is illegal here (MCU and map are on different chips) and the
attached form is required; quartzite has no such form, no rule that names the SPI handle or the
frame, and no WCET or failure rule for the transfer. By quartzite 17.2a the store is legal and is
an ordinary register store, which has no meaning for an FPGA behind SPI. Either reading leaves the
0.1 quartzite import layer without a lowering, and the 20 us `regen` row has no cost term for the
link (one 32-bit frame at the 10 MHz `f_sck_max` of galena 6.11.2 is 3.2 us of the 4 us budget
before any framing).

Minimal edit, two parts:
1. Delete the unowned promises from galena (galena must not define quartzite syntax):
   - galena/6_8_register_map.md l.89, delete: ` Quartzite imports `use galena:top.memmap as soc;` and gets typed register access at each base (`soc.uart0.ctrl`, with the ops `.read()`, `.modify()`, `.write()`, `.clear()`, `.set()`, `.take()`); one block alone is `use galena:top.uart0.regmap as uart0_regs;` for an instance `uart0` (`top` is the design name of 6.3, then the block segment, then the carry name).`
     new: ` Quartzite imports one block as `use galena:top.uart0.regmap as uart0_regs;` (quartzite 17.2a).`
   - galena/6_8_register_map.md l.90: replace the bullet up to "(quartzite s16)." with
     `- How the program reaches the map (the bus, its base, a link from another chip) is quartzite 17.2a's; galena states none of it.`
     keeping the sentences from "The bridge never retries (decision Q233)" on.
2. One owner rule in quartzite 17.2a (needs a numbered decision; this is the one finding here that
   cannot be closed by deletion). Narrowest form that keeps slice 2: the import names its transport,
   `use galena:<top>.regmap as <name> over <handle> speaks <proto>;`, each operation is a transfer of
   that proto with the handle's bound in the RTA row, and without `over` the map is MMIO on an MCU
   external-bus region the program places. G.1b and 17.2a's example gain the `over` clause. The
   alternative (v0 = MMIO only, link-attached maps v0.5) deletes more but removes `esc_f` from 0.2.
   Not designed further here; recorded so 0.1 does not freeze 17.2a without it.

### F4 (S1, unimplementable as written; cuprite 0.1) -- a `bits<w>` interface field cannot be bound by cuprite

Texts:
- galena 6.10: `Interface@1` fields `{name, dir, role, io_standard, drive}` (same list in CANON K8
  l.130); the literal allows `<type>` = `bool` or `bits<w>`; "a `bits<w>` field is bound bit by bit
  by the board"; 6.11.2 exports `gates: out bits<6>`, `brake: out bits<2>`.
- cuprite 7.6: "a net that lists the member `fpga_if.<port>` also lists exactly one pin of the FPGA
  part ... Each `fpga_if` port is a member of exactly one net. A port that is a member of no net is
  ... `C50101 unconnected_pin`".
- No cuprite text or example spells a per-bit member (`esc_f` is given as a six-line diff; its gate
  nets are not printed), and the carry has no type or width field.

Scenario: `esc_f`. Galena exports `gates: out bits<6>`. Cuprite (shipped in 0.1) reads
`Interface@1`: the carry does not say `gates` is 6 wide, so cuprite cannot enumerate its bits,
cannot raise `C50101 unconnected_pin` for an unbound bit, and has no `pin_map` key per bit; by 7.6
the port is a member of exactly one net with exactly one ball, so six gate nets cannot bind it.
Galena then needs "one location line per `top.interface` field from `pin_map`" for a 6-pin field
and refuses `G90105 constraint_unsupported`. The E11 placement-group rule (cuprite 7.5,
"no other `bits<w>` field is constrained") presumes a binding that no text defines.

Minimal edit (one field, one sentence; a 0.1 cuprite reader should carry it from the start):
- galena/6_10_imports_and_exports.md table row 1 and lithos/registry/CANON.md K8 `interface` row:
  old: `{name, dir, role, io_standard, drive}`
  new: `{name, dir, width, role, io_standard, drive}` (`width` 1 for `bool`, `w` for `bits<w>`)
- cuprite/7_6_interface_protos.md, after "Each `fpga_if` port is a member of exactly one net.":
  add: ` A field of `width` w > 1 is the w ports `fpga_if.<field>[0]` .. `fpga_if.<field>[w-1]`, each bound as above; `pin_map` keys them the same way.`
Deletion alternative (v0 interface fields are `bool` only) rewrites galena 6.11.2, its cards and
the placement-group text: larger, rejected.
Not verified: that `qualified` in cuprite 7.3a admits an index segment (`q[0]` is used as an
instance path, so it probably does); check before applying.

## 2. S2 (brief)

- S2-1. CANON K44 says the board publishes "`mh<k>` per mounting hole"; cuprite 7.3 and hematite 11.8
  key the datum by the declared part name (`<alias>.<hole>`). A hole part named `hole_nw` has two
  readings. Edit CANON K44: `mh<k>` per mounting hole -> `<name>` per mounting hole.
- S2-2. galena 6.10 row `regmap` says the subject is `galena:<design>.<block>.regmap`, 6.8 says
  `galena:<top>.<block>.regmap` and treats design and top as distinct words (6.3). Not traced to a
  failing case; one word should be used.

## 3. Process notes

- The proposed edits are not applied (docs/spec/ is read-only for this ticket). Each S1 needs a
  DECISIONS row (next free ids per handoff section 2) and, for F2, a CODES.md / registry change.
- F1, F3, F4 should be decided before the 0.1 crates that implement `#fit` resolution, quartzite
  17.2a and the cuprite `Interface@1` reader are frozen.
