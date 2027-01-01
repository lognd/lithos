# 7.16 Views

Status: current


Up: [cuprite index](README.md) | Prev: [7.15 Bring-up plan](7_15_bring_up_plan.md) | Next: [7.17 Carries](7_17_carries.md)

Seeing function is a view over one model; no view is a second source. `lithos view` regenerates each; every cell carries the `est`, `meas` or `op` tag of chapter 3, 3.6.

| View | Shows |
|---|---|
| `power_tree` | every source (port, regulator, `Supply`) and the rails and loads below it, per power mode, with band margins |
| `schematic` | one sheet per `module`: the paths in the names of `board_netlist` give the sheets, and a net with members on two of them crosses there; nets by reference; never a source |
| `bom` | v0 (decision N14-C149, amends Q65): `lithos view bom <board> [--build <point>]`, one list per `.build` point (one list when the board has no `.build` axis). One row per distinct fitted part identity: `item`, `qty`, `refs`, `mpn`, `maker`, `footprint`, `value` (the spec of a `generic.<class>` part, which is not an orderable line and is marked `sketch`), `alternates` (the other members of an `any_of`). Below the rows: `dnp`, the references fitted at another point and not at this one, and the `placement: .off_board` parts. Derived from `board_netlist` and the `refdes` carry, written as text and as `derived/cuprite/<board>@<rev>/bom[.<point>].csv`; never a source, and no price, stock or supplier field |
| `pinout` | per part and per port, each pin's role, function (`af`), net and reset state |
| `wires` | the system wiring list from mates, routes and the family mate tables: every conductor end to end |
| `path` | one signal or supply from end to end across boards, harnesses and mates, with the band at each hop |
| `refs` | every reference, bond, termination and barrier; loops highlighted ([7.7](7_7_reference_layer.md)) |
| `sequence` | the derived power-up order, and an authored `bringup` order beside it ([7.15](7_15_bring_up_plan.md)) |
| `.view` gutter | per line of source: `v i p margin` with grade and tag, derived `pcb_intent` rows marked |

`lithos why <row>` prints the derivation behind any cell or claim row (for example which loads sum into a budget margin, or the five inlined literals of a derived `dead_time` row and the facet rows they came from).

**Reviewing a derived schematic view** (decision Q104). The `schematic` view is one sheet per `module`, with nets drawn by reference name (no wire is drawn between sheets) and parts in canonical netlist order; for one source hash it is byte-identical on every run, so a drawing can be diffed. Its drawing style is not normative. A design review binds to source lines, not to the drawing: a reviewed revision is the `@rev` plus the source hash, and a review comment names a source span. A team whose review gate is a signed schematic keeps its review on its existing ECAD outputs until it adopts cuprite source as the reviewed artifact (decision Q738: the regenerated drawing is a view, so a signature on it would bind nothing that cannot change).

Up: [cuprite index](README.md) | Prev: [7.15 Bring-up plan](7_15_bring_up_plan.md) | Next: [7.17 Carries](7_17_carries.md)
